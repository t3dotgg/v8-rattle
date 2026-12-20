// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-typed-array-gen.cc, src/builtins/builtins-typed-array-gen.h

use crate::builtin_definitions::builtin;
use crate::gen_::torque_generated::csa_types::TorqueStructTypedArrayElementsInfo;
use crate::gen_::torque_generated::exported_macros_assembler::TorqueGeneratedExportedMacrosAssembler;
use crate::include::v8_internal::HEAP_OBJECT_TAG;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::functional::function_7;
use crate::lib::optional::{NULLOPT, optional};
use crate::lib::source_location::source_location;
use crate::lib::utility::make_pair;
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_1};
use crate::src::base::flags::Flags;
use crate::src::base::logging::unreachable;
use crate::src::base::macros::arraysize;
use crate::src::builtins::builtins::Generate;
use crate::src::builtins::builtins_collections_gen::Call;
use crate::src::builtins::builtins_descriptors::{
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_121,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_122,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_123,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_127,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_128,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_33,
};
use crate::src::builtins::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_1105_VALUE, SOURCE_LOCATION_IMPL_1327_VALUE, SOURCE_LOCATION_IMPL_15_VALUE,
    SOURCE_LOCATION_IMPL_1733_VALUE, SOURCE_LOCATION_IMPL_1756_VALUE, SOURCE_LOCATION_IMPL_1836_VALUE,
    SOURCE_LOCATION_IMPL_285_VALUE, SOURCE_LOCATION_IMPL_55_VALUE, SOURCE_LOCATION_IMPL_685_VALUE,
    SOURCE_LOCATION_IMPL_770_VALUE, SOURCE_LOCATION_IMPL_879_VALUE, SOURCE_LOCATION_IMPL_933_VALUE,
};
use crate::src::builtins::copies::src::codegen::tnode::{
    MACHINE_REPRESENTATION_OF_VALUE, PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T, PHI_MACHINE_REPRESENTATION_OF_MAP,
};
use crate::src::codegen::code_stub_assembler::{AllocationFlag, CodeStubArguments, CodeStubAssembler, StoreElement};
use crate::src::codegen::define_code_stub_assembler_macros::{bind, bind_2};
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::tnode::{
    BoolT, ExternalPointerHandleT, Float16RawBitsT, Float32T, Float64T, Int32T, IntPtrT, IntegralT,
    MACHINE_REPRESENTATION_OF_VALUE_2, MachineRepresentationOf, PHI_MACHINE_REPRESENTATION_OF_UINT_PTR_T, RawPtrT,
    TNode, TNodeByteArraySmi, UintPtrT, Word32T, WordT,
};
use crate::src::common::globals::{BranchHint, GotoHint, TAGGED_SIZE, TypedArrayAccessMode};
use crate::src::common::message_template::MessageTemplate;
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerCheckedNode, CodeAssemblerLabel, CodeAssemblerLabelType, CodeAssemblerState, Parameter,
    TypedCodeAssemblerVariable, cast_4,
};
use crate::src::objects::bigint::BigInt;
use crate::src::objects::contexts::{Context, ContextField};
use crate::src::objects::elements_kind::{ElementsKind, elements_kind_to_shift_size};
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::fixed_primitive_array::ByteArray;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_array_buffer::{JSArrayBuffer, JSArrayBufferView, JSTypedArray};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSAPIObjectWithEmbedderSlots, JSObject};
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::union::{UnionHeapNumberBigInt, UnionHeapNumberBigInt_4, UnionHeapObject};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::runtime::runtime::FunctionId;
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedArrayBuiltinsAssembler {
    pub base: CodeStubAssembler,
}

impl TypedArrayBuiltinsAssembler {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn is_track_array_buffer_views_enabled(this: *mut Self) -> TNode<BoolT> {
        CodeStubAssembler::load_runtime_flag(
            this as *mut CodeStubAssembler,
            ExternalReference::address_of_track_array_buffer_views_flag(),
        )
    }
}

impl rt::Destroy for TypedArrayBuiltinsAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut TypedArrayBuiltinsAssembler) { TypedArrayBuiltinsAssembler::destroy(this) }
}

impl TypedArrayBuiltinsAssembler {
    // -----------------------------------------------------------------------------
    // ES6 section 22.2 TypedArray Objects

    /// Sets the embedder fields to 0 for a TypedArray which is under construction.
    pub unsafe fn setup_typed_array_embedder_fields(this: *mut Self, holder: TNode<JSTypedArray>) {
        CodeStubAssembler::initialize_jsapi_object_with_embedder_slots_cpp_heap_wrapper_ptr(
            this as *mut CodeStubAssembler,
            TNode::<JSAPIObjectWithEmbedderSlots>::from_t_node_js_typed_array(holder),
        );
        let mut offset = JSTypedArray::HEADER_SIZE;
        while offset < JSTypedArray::SIZE_WITH_EMBEDDER_FIELDS {
            // TODO(v8:10391, saelo): Handle external pointers in EmbedderDataSlot
            CodeStubAssembler::store_object_field(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::from_t_node_js_typed_array(holder),
                offset,
                CodeAssembler::smi_constant_i32(&raw mut (*this).base.base_code_assembler, 0),
            );
            offset += TAGGED_SIZE;
        }
    }

    /// Allocate a new ArrayBuffer and initialize it with empty properties and
    /// elements.
    /// TODO(bmeurer,v8:4153): Rename this and maybe fix up the implementation a bit.
    pub unsafe fn allocate_empty_on_heap_buffer(this: *mut Self, context: TNode<Context>) -> TNode<JSArrayBuffer> {
        let native_context = CodeStubAssembler::load_native_context(this as *mut CodeStubAssembler, context);
        let map = <CodeAssemblerCheckedNode<Object, true>>::to_map_t_node(&mut CodeAssembler::cast_t_node::<Object>(
            &raw mut (*this).base.base_code_assembler,
            TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_3(
                &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                TNode::<Context>::from_t_node_native_context(native_context),
                ContextField::ARRAY_BUFFER_MAP_INDEX as i32,
            ),
            rt::EMPTY.as_ptr(),
        ));
        let empty_fixed_array = TNode::<FixedArray>::from_t_node_read_only(
            CodeStubAssembler::empty_fixed_array_constant(this as *mut CodeStubAssembler),
        );
        let buffer = CodeAssembler::unchecked_cast_t_node::<HeapObject, JSArrayBuffer>(
            &raw mut (*this).base.base_code_assembler,
            CodeStubAssembler::allocate_i32(
                this as *mut CodeStubAssembler,
                JSArrayBuffer::SIZE_WITH_EMBEDDER_FIELDS,
                <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
            ),
        );
        CodeStubAssembler::store_map_no_write_barrier_map(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_js_array_buffer(buffer),
            map,
        );
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<
            FixedArray,
            { MACHINE_REPRESENTATION_OF_VALUE_2 as u8 },
        >(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_js_array_buffer(buffer),
            offset_of!(JSArray, base.base.properties_or_hash) as i32,
            empty_fixed_array,
        );
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<
            FixedArray,
            { MACHINE_REPRESENTATION_OF_VALUE_2 as u8 },
        >(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_js_array_buffer(buffer),
            offset_of!(JSObject, elements) as i32,
            empty_fixed_array,
        );
        let bitfield_value: i32 = (1 << BIT_FIELD_SHIFT_0) | (1 << BIT_FIELD_SHIFT_1);
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<Int32T, { MACHINE_REPRESENTATION_OF_VALUE as u8 }>(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_js_array_buffer(buffer),
            offset_of!(JSArrayBuffer, bit_field) as i32,
            CodeAssembler::int32_constant(&raw mut (*this).base.base_code_assembler, bitfield_value),
        );
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<
            Smi,
            { MachineRepresentationOf::<Smi>::VALUE as u8 },
        >(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_js_array_buffer(buffer),
            offset_of!(JSArrayBuffer, views_or_detach_key) as i32,
            CodeAssembler::smi_constant_i32(&raw mut (*this).base.base_code_assembler, JSArrayBuffer::NO_VIEW.value()),
        );
        CodeStubAssembler::store_bounded_size_to_object(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_js_array_buffer(buffer),
            offset_of!(JSArrayBuffer, raw_byte_length) as i32,
            CodeAssembler::uint_ptr_constant(&raw mut (*this).base.base_code_assembler, 0),
        );
        CodeStubAssembler::store_bounded_size_to_object(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_js_array_buffer(buffer),
            offset_of!(JSArrayBuffer, raw_max_byte_length) as i32,
            CodeAssembler::uint_ptr_constant(&raw mut (*this).base.base_code_assembler, 0),
        );
        CodeStubAssembler::store_sandboxed_pointer_to_object(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_js_array_buffer(buffer),
            offset_of!(JSArrayBuffer, backing_store) as i32,
            CodeStubAssembler::empty_backing_store_buffer_constant(this as *mut CodeStubAssembler),
        );
        // When pointer compression is enabled, the extension slot contains a
        // (lazily-initialized) external pointer handle.
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<
            ExternalPointerHandleT,
            { MACHINE_REPRESENTATION_OF_VALUE as u8 },
        >(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_js_array_buffer(buffer),
            offset_of!(JSArrayBuffer, extension) as i32,
            CodeAssembler::external_pointer_handle_null_constant(&raw mut (*this).base.base_code_assembler),
        );
        CodeStubAssembler::initialize_jsapi_object_with_embedder_slots_cpp_heap_wrapper_ptr(
            this as *mut CodeStubAssembler,
            TNode::<JSAPIObjectWithEmbedderSlots>::from_t_node_js_array_buffer(buffer),
        );
        let mut offset = JSArrayBuffer::HEADER_SIZE;
        while offset < JSArrayBuffer::SIZE_WITH_EMBEDDER_FIELDS {
            // TODO(v8:10391, saelo): Handle external pointers in EmbedderDataSlot
            CodeStubAssembler::store_object_field_no_write_barrier_i32::<
                Smi,
                { MachineRepresentationOf::<Smi>::VALUE as u8 },
            >(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::from_t_node_js_array_buffer(buffer),
                offset,
                CodeAssembler::smi_constant_i32(&raw mut (*this).base.base_code_assembler, 0),
            );
            offset += TAGGED_SIZE;
        }
        buffer
    }
}

impl Generate {
    pub unsafe fn TypedArrayBaseConstructor(state: *mut CodeAssemblerState) {
        rt::object!(assembler = TypedArrayBaseConstructorAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"TypedArrayBaseConstructor".as_ptr(),
            c"../../src/builtins/builtins-typed-array-gen.cc".as_ptr(),
            99,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::TypedArrayBaseConstructor);
        TypedArrayBaseConstructorAssembler::generate_typed_array_base_constructor_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedArrayBaseConstructorAssembler {
    pub base: TypedArrayBuiltinsAssembler,
}

impl TypedArrayBaseConstructorAssembler {
    pub unsafe fn generate_typed_array_base_constructor_impl(this: *mut Self) {
        let context = Self::parameter(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_127::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_770_VALUE.p() }),
        );
        CodeStubAssembler::throw_type_error(
            &raw mut (*this).base.base,
            context,
            MessageTemplate::ConstructAbstractClass,
            c"TypedArray".as_ptr(),
            std::ptr::null::<i8>(),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TypedArrayBuiltinsAssembler::destroy(this as *mut TypedArrayBuiltinsAssembler);
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_127,
        loc: SourceLocation,
    ) -> TNode<Context> {
        CodeAssembler::parameter_context(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        TypedArrayBuiltinsAssembler::construct(this as *mut TypedArrayBuiltinsAssembler, state);
    }
}

impl rt::Destroy for TypedArrayBaseConstructorAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut TypedArrayBaseConstructorAssembler) {
        TypedArrayBaseConstructorAssembler::destroy(this)
    }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-typedarray-constructors
    pub unsafe fn TypedArrayConstructor(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-typedarray-constructors
        rt::object!(assembler = TypedArrayConstructorAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"TypedArrayConstructor".as_ptr(),
            c"../../src/builtins/builtins-typed-array-gen.cc".as_ptr(),
            106,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::TypedArrayConstructor);
        TypedArrayConstructorAssembler::generate_typed_array_constructor_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedArrayConstructorAssembler {
    pub base: TypedArrayBuiltinsAssembler,
}

impl TypedArrayConstructorAssembler {
    pub unsafe fn generate_typed_array_constructor_impl(this: *mut Self) {
        let context = Self::parameter::<Context>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_33::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_685_VALUE.p() }),
        );
        let target = Self::parameter::<JSFunction>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_33::JSTarget,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_55_VALUE.p() }),
        );
        let new_target = Self::parameter::<Object>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_33::JSNewTarget,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1733_VALUE.p() }),
        );
        let argc = CodeAssembler::change_int32_to_int_ptr(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Word32T>::from_t_node_int32_t(Self::unchecked_parameter(
                this,
                BuiltinArrayIncludesInterfaceDescriptorParameterIndices_33::JSActualArgumentsCount,
            )),
        );
        rt::local!(args = CodeStubArguments::construct(&raw mut (*this).base.base, argc));
        let arg1 = TNode::<Object>::from_t_node_js_any(CodeStubArguments::get_optional_argument_value_i32(args, 0));
        let arg2 = TNode::<Object>::from_t_node_js_any(CodeStubArguments::get_optional_argument_value_i32(args, 1));
        let arg3 = TNode::<Object>::from_t_node_js_any(CodeStubArguments::get_optional_argument_value_i32(args, 2));
        // If new_target is undefined, throw a type_error exception.
        // All the TypedArray constructors have this as the first step:
        // https://tc39.es/ecma262/#sec-typedarray-constructors
        rt::object!(
            throwtypeerror = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_undefined(
                &raw mut (*this).base.base,
                new_target,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1756_VALUE.p() }),
            )),
            throwtypeerror,
            GotoHint::None,
        );
        let result = CodeAssembler::call_builtin_t_node_t_node::<
            JSFunction,
            Object,
            Object,
            Object,
            Object,
            UnionHeapNumberBigInt,
        >(
            &raw mut (*this).base.base.base_code_assembler,
            builtin::CreateTypedArray,
            TNode::<Object>::from_t_node_context(context),
            target,
            new_target,
            arg1,
            arg2,
            arg3,
        );
        CodeStubArguments::pop_and_return(args, result);
        bind_2!(this, throwtypeerror);
        let name =
            <CodeAssemblerCheckedNode<Object, true>>::to_string_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssembler::call_runtime_object_function_id::<JSFunction, Object>(
                    &raw mut (*this).base.base.base_code_assembler,
                    FunctionId::GetFunctionName,
                    TNode::<Object>::from_t_node_context(context),
                    target,
                ),
                rt::EMPTY.as_ptr(),
            ));
        CodeStubAssembler::throw_type_error_object(
            &raw mut (*this).base.base,
            context,
            MessageTemplate::ConstructorNotFunction,
            optional::<TNode<Object>>::from_v_6::<TNode<String>, String>(name),
            optional::<TNode<Object>>::from_nullopt_t(NULLOPT),
            optional::<TNode<Object>>::from_nullopt_t(NULLOPT),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TypedArrayBuiltinsAssembler::destroy(this as *mut TypedArrayBuiltinsAssembler);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_33,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        // https://tc39.es/ecma262/#sec-typedarray-constructors
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        TypedArrayBuiltinsAssembler::construct(this as *mut TypedArrayBuiltinsAssembler, state);
        // https://tc39.es/ecma262/#sec-typedarray-constructors
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_33,
    ) -> TNode<Int32T> {
        // https://tc39.es/ecma262/#sec-typedarray-constructors
        CodeAssembler::unchecked_parameter::<Int32T>(&raw mut (*this).base.base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for TypedArrayConstructorAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut TypedArrayConstructorAssembler) { TypedArrayConstructorAssembler::destroy(this) }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-get-%typedarray%.prototype.bytelength
    pub unsafe fn TypedArrayPrototypeByteLength(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-get-%typedarray%.prototype.bytelength
        rt::object!(assembler = TypedArrayPrototypeByteLengthAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"TypedArrayPrototypeByteLength".as_ptr(),
            c"../../src/builtins/builtins-typed-array-gen.cc".as_ptr(),
            137,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::TypedArrayPrototypeByteLength);
        TypedArrayPrototypeByteLengthAssembler::generate_typed_array_prototype_byte_length_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedArrayPrototypeByteLengthAssembler {
    pub base: TypedArrayBuiltinsAssembler,
}

impl TypedArrayPrototypeByteLengthAssembler {
    pub unsafe fn generate_typed_array_prototype_byte_length_impl(this: *mut Self) {
        let method_name: *const i8 = c"get TypedArray.prototype.byteLength".as_ptr();
        let context = Self::parameter::<Context>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_121::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_933_VALUE.p() }),
        );
        let receiver = Self::parameter::<Object>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_121::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1327_VALUE.p() }),
        );
        rt::object!(
            variable_length = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            normal = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            zero = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        // Check if the {receiver} is actually a JSTypedArray.
        CodeStubAssembler::throw_if_not_js_typed_array(
            &raw mut (*this).base.base,
            context,
            receiver,
            zero,
            method_name,
        );
        let receiver_array = <CodeAssemblerCheckedNode<Object, true>>::to_js_typed_array_t_node(
            &mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base.base_code_assembler,
                receiver,
                rt::EMPTY.as_ptr(),
            ),
        );
        let receiver_buffer = CodeStubAssembler::load_js_array_buffer_view_buffer(
            &raw mut (*this).base.base,
            TNode::<JSArrayBufferView>::from_t_node_js_typed_array(receiver_array),
        );
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(TorqueGeneratedExportedMacrosAssembler::IsVariableLengthJSArrayBufferView(
                &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
                TNode::<JSArrayBufferView>::from_t_node_js_typed_array(receiver_array),
            )),
            variable_length,
            normal,
            BranchHint::None,
        );
        bind_2!(this, variable_length);
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_number(CodeStubAssembler::change_uint_ptr_to_tagged(
                &raw mut (*this).base.base,
                CodeStubAssembler::load_variable_length_js_typed_array_byte_length(
                    &raw mut (*this).base.base,
                    context,
                    receiver_array,
                    receiver_buffer,
                ),
            )),
        );
        bind_2!(this, normal);
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(TorqueGeneratedExportedMacrosAssembler::IsDetachedBuffer(
                &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
                receiver_buffer,
            )),
            zero,
            GotoHint::None,
        );
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_number(CodeStubAssembler::change_uint_ptr_to_tagged(
                &raw mut (*this).base.base,
                CodeStubAssembler::load_js_array_buffer_view_byte_length(
                    &raw mut (*this).base.base,
                    TNode::<JSArrayBufferView>::from_t_node_js_typed_array(receiver_array),
                ),
            )),
        );
        bind_2!(this, zero);
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_smi(CodeAssembler::smi_constant_i32(
                &raw mut (*this).base.base.base_code_assembler,
                0,
            )),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TypedArrayBuiltinsAssembler::destroy(this as *mut TypedArrayBuiltinsAssembler);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_121,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        // https://tc39.es/ecma262/#sec-get-%typedarray%.prototype.bytelength
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        TypedArrayBuiltinsAssembler::construct(this as *mut TypedArrayBuiltinsAssembler, state);
        // https://tc39.es/ecma262/#sec-get-%typedarray%.prototype.bytelength
    }
}

impl rt::Destroy for TypedArrayPrototypeByteLengthAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut TypedArrayPrototypeByteLengthAssembler) {
        TypedArrayPrototypeByteLengthAssembler::destroy(this)
    }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-get-%typedarray%.prototype.byteoffset
    pub unsafe fn TypedArrayPrototypeByteOffset(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-get-%typedarray%.prototype.byteoffset
        rt::object!(assembler = TypedArrayPrototypeByteOffsetAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"TypedArrayPrototypeByteOffset".as_ptr(),
            c"../../src/builtins/builtins-typed-array-gen.cc".as_ptr(),
            171,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::TypedArrayPrototypeByteOffset);
        TypedArrayPrototypeByteOffsetAssembler::generate_typed_array_prototype_byte_offset_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedArrayPrototypeByteOffsetAssembler {
    pub base: TypedArrayBuiltinsAssembler,
}

impl TypedArrayPrototypeByteOffsetAssembler {
    pub unsafe fn generate_typed_array_prototype_byte_offset_impl(this: *mut Self) {
        let method_name: *const i8 = c"get TypedArray.prototype.byteOffset".as_ptr();
        let context = Self::parameter::<Context>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_122::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_285_VALUE.p() }),
        );
        let receiver = Self::parameter::<Object>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_122::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_879_VALUE.p() }),
        );
        rt::object!(
            detached_or_oob = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            not_detached_nor_oob = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        // Check if the {receiver} is actually a JSTypedArray.
        CodeStubAssembler::throw_if_not_js_typed_array(
            &raw mut (*this).base.base,
            context,
            receiver,
            detached_or_oob,
            method_name,
        );
        // Default to zero if the {receiver}s buffer was detached / out of bounds.
        CodeStubAssembler::is_js_array_buffer_view_detached_or_out_of_bounds(
            &raw mut (*this).base.base,
            <CodeAssemblerCheckedNode<Object, true>>::to_js_array_buffer_view_t_node(
                &mut CodeAssembler::cast_t_node::<Object>(
                    &raw mut (*this).base.base.base_code_assembler,
                    receiver,
                    rt::EMPTY.as_ptr(),
                ),
            ),
            detached_or_oob,
            not_detached_nor_oob,
        );
        bind_2!(this, detached_or_oob);
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_number(CodeStubAssembler::change_uint_ptr_to_tagged(
                &raw mut (*this).base.base,
                CodeAssembler::uint_ptr_constant(&raw mut (*this).base.base.base_code_assembler, 0),
            )),
        );
        bind_2!(this, not_detached_nor_oob);
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_number(CodeStubAssembler::change_uint_ptr_to_tagged(
                &raw mut (*this).base.base,
                CodeStubAssembler::load_js_array_buffer_view_byte_offset(
                    &raw mut (*this).base.base,
                    <CodeAssemblerCheckedNode<Object, true>>::to_js_array_buffer_view_t_node(
                        &mut CodeAssembler::cast_t_node::<Object>(
                            &raw mut (*this).base.base.base_code_assembler,
                            receiver,
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                ),
            )),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TypedArrayBuiltinsAssembler::destroy(this as *mut TypedArrayBuiltinsAssembler);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_122,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        // https://tc39.es/ecma262/#sec-get-%typedarray%.prototype.byteoffset
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        TypedArrayBuiltinsAssembler::construct(this as *mut TypedArrayBuiltinsAssembler, state);
        // https://tc39.es/ecma262/#sec-get-%typedarray%.prototype.byteoffset
    }
}

impl rt::Destroy for TypedArrayPrototypeByteOffsetAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut TypedArrayPrototypeByteOffsetAssembler) {
        TypedArrayPrototypeByteOffsetAssembler::destroy(this)
    }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-get-%typedarray%.prototype.length
    pub unsafe fn TypedArrayPrototypeLength(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-get-%typedarray%.prototype.length
        rt::object!(assembler = TypedArrayPrototypeLengthAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"TypedArrayPrototypeLength".as_ptr(),
            c"../../src/builtins/builtins-typed-array-gen.cc".as_ptr(),
            193,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::TypedArrayPrototypeLength);
        TypedArrayPrototypeLengthAssembler::generate_typed_array_prototype_length_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedArrayPrototypeLengthAssembler {
    pub base: TypedArrayBuiltinsAssembler,
}

impl TypedArrayPrototypeLengthAssembler {
    pub unsafe fn generate_typed_array_prototype_length_impl(this: *mut Self) {
        let method_name: *const i8 = c"get TypedArray.prototype.length".as_ptr();
        let context = Self::parameter::<Context>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_123::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_15_VALUE.p() }),
        );
        let receiver = Self::parameter::<Object>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_123::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1836_VALUE.p() }),
        );
        rt::object!(
            detached = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            end = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        // Check if the {receiver} is actually a JSTypedArray.
        CodeStubAssembler::throw_if_not_js_typed_array(
            &raw mut (*this).base.base,
            context,
            receiver,
            detached,
            method_name,
        );
        let receiver_array = <CodeAssemblerCheckedNode<Object, true>>::to_js_typed_array_t_node(
            &mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base.base_code_assembler,
                receiver,
                rt::EMPTY.as_ptr(),
            ),
        );
        rt::object!(
            TypedCodeAssemblerVariable<UintPtrT>,
            length = TypedCodeAssemblerVariable::<UintPtrT>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_UINT_PTR_T as u8 },
            >(&raw mut (*this).base.base.base_code_assembler)
        );
        TypedCodeAssemblerVariable::<UintPtrT>::assign(
            length,
            CodeStubAssembler::load_js_typed_array_length_and_validate(
                &raw mut (*this).base.base,
                receiver_array,
                TypedArrayAccessMode::Read,
                detached,
                optional::<TNode<Int32T>>::from_nullopt_t(NULLOPT),
            ),
        );
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_number(CodeStubAssembler::change_uint_ptr_to_tagged(
                &raw mut (*this).base.base,
                TypedCodeAssemblerVariable::<UintPtrT>::value(length),
            )),
        );
        bind_2!(this, detached);
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_number(CodeStubAssembler::change_uint_ptr_to_tagged(
                &raw mut (*this).base.base,
                CodeAssembler::uint_ptr_constant(&raw mut (*this).base.base.base_code_assembler, 0),
            )),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TypedArrayBuiltinsAssembler::destroy(this as *mut TypedArrayBuiltinsAssembler);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_123,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        // https://tc39.es/ecma262/#sec-get-%typedarray%.prototype.length
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        TypedArrayBuiltinsAssembler::construct(this as *mut TypedArrayBuiltinsAssembler, state);
        // https://tc39.es/ecma262/#sec-get-%typedarray%.prototype.length
    }
}

impl rt::Destroy for TypedArrayPrototypeLengthAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut TypedArrayPrototypeLengthAssembler) {
        TypedArrayPrototypeLengthAssembler::destroy(this)
    }
}

impl TypedArrayBuiltinsAssembler {
    /// Returns true if kind is either UINT8_ELEMENTS, UINT8_CLAMPED_ELEMENTS,
    /// RAB_GSAB_UINT8_ELEMENTS, or RAB_GSAB_UINT8_CLAMPED_ELEMENTS.
    pub unsafe fn is_uint8_elements_kind(this: *mut Self, kind: TNode<Int32T>) -> TNode<BoolT> {
        CodeAssembler::word32_or_bool_t(
            &raw mut (*this).base.base_code_assembler,
            CodeAssembler::word32_or_bool_t(
                &raw mut (*this).base.base_code_assembler,
                CodeAssembler::word32_equal_word32_t(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<Word32T>::from_t_node_int32_t(kind),
                    TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                        &raw mut (*this).base.base_code_assembler,
                        ElementsKind::UINT8_ELEMENTS as i32,
                    )),
                ),
                CodeAssembler::word32_equal_word32_t(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<Word32T>::from_t_node_int32_t(kind),
                    TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                        &raw mut (*this).base.base_code_assembler,
                        ElementsKind::UINT8_CLAMPED_ELEMENTS as i32,
                    )),
                ),
            ),
            CodeAssembler::word32_or_bool_t(
                &raw mut (*this).base.base_code_assembler,
                CodeAssembler::word32_equal_word32_t(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<Word32T>::from_t_node_int32_t(kind),
                    TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                        &raw mut (*this).base.base_code_assembler,
                        ElementsKind::RAB_GSAB_UINT8_ELEMENTS as i32,
                    )),
                ),
                CodeAssembler::word32_equal_word32_t(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<Word32T>::from_t_node_int32_t(kind),
                    TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                        &raw mut (*this).base.base_code_assembler,
                        ElementsKind::RAB_GSAB_UINT8_CLAMPED_ELEMENTS as i32,
                    )),
                ),
            ),
        )
    }

    /// Returns true if kind is either BIGINT64_ELEMENTS, BIGUINT64_ELEMENTS,
    /// RAB_GSAB_BIGINT64_ELEMENTS, or RAB_GSAB_BIGUINT64_ELEMENTS.
    pub unsafe fn is_bigint64_elements_kind(this: *mut Self, kind: TNode<Int32T>) -> TNode<BoolT> {
        const { assert!(ElementsKind::BIGUINT64_ELEMENTS as i32 + 1 == ElementsKind::BIGINT64_ELEMENTS as i32) };
        CodeAssembler::word32_or_bool_t(
            &raw mut (*this).base.base_code_assembler,
            CodeStubAssembler::is_elements_kind_in_range(
                this as *mut CodeStubAssembler,
                kind,
                ElementsKind::BIGUINT64_ELEMENTS,
                ElementsKind::BIGINT64_ELEMENTS,
            ),
            CodeStubAssembler::is_elements_kind_in_range(
                this as *mut CodeStubAssembler,
                kind,
                ElementsKind::RAB_GSAB_BIGUINT64_ELEMENTS,
                ElementsKind::RAB_GSAB_BIGINT64_ELEMENTS,
            ),
        )
    }

    /// Returns the byte size of an element for a TypedArray elements kind.
    pub unsafe fn get_typed_array_element_size(this: *mut Self, elements_kind: TNode<Int32T>) -> TNode<IntPtrT> {
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            element_size = TypedCodeAssemblerVariable::<IntPtrT>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        {
            rt::temp!(t, function_7<u8, i32>);
            Self::dispatch_typed_array_by_elements_kind(this, TNode::<Word32T>::from_t_node_int32_t(elements_kind), {
                <function_7<u8, i32>>::construct::<GetTypedArrayElementSizeClosure>(
                    t.p(),
                    GetTypedArrayElementSizeClosure { element_size, this_: this },
                );
                t.live()
            });
        }
        TypedCodeAssemblerVariable::<IntPtrT>::value(element_size)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetTypedArrayElementSizeClosure {
    pub element_size: *mut TypedCodeAssemblerVariable<IntPtrT>,
    pub this_: *mut TypedArrayBuiltinsAssembler,
}

impl GetTypedArrayElementSizeClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, el_kind: ElementsKind, size: i32, typed_array_fun_index: i32) {
        TypedCodeAssemblerVariable::<IntPtrT>::assign(
            (*this).element_size,
            CodeAssembler::int_ptr_constant(&raw mut (*(*this).this_).base.base_code_assembler, size as isize),
        );
    }
}

impl Call<ElementsKind, i32, i32> for GetTypedArrayElementSizeClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, el_kind: ElementsKind, size: i32, typed_array_fun_index: i32) {
        GetTypedArrayElementSizeClosure::call(this, el_kind, size, typed_array_fun_index)
    }
}

impl TypedArrayBuiltinsAssembler {
    /// Returns information (byte size and map) about a TypedArray's elements.
    pub unsafe fn get_typed_array_elements_info(
        this: *mut Self,
        typed_array: TNode<JSTypedArray>,
    ) -> TorqueStructTypedArrayElementsInfo {
        Self::get_typed_array_elements_info_map(
            this,
            CodeStubAssembler::load_map(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::from_t_node_js_typed_array(typed_array),
            ),
        )
    }

    pub unsafe fn get_typed_array_elements_info_map(
        this: *mut Self,
        map: TNode<Map>,
    ) -> TorqueStructTypedArrayElementsInfo {
        let elements_kind = CodeStubAssembler::load_map_elements_kind(this as *mut CodeStubAssembler, map);
        rt::object!(
            TypedCodeAssemblerVariable<UintPtrT>,
            var_size_log2 = TypedCodeAssemblerVariable::<UintPtrT>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_UINT_PTR_T as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        rt::object!(
            TypedCodeAssemblerVariable<Map>,
            var_map = TypedCodeAssemblerVariable::<Map>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_MAP as u8 }>(
                &raw mut (*this).base.base_code_assembler
            )
        );
        ReadOnlyRoots::from_isolate(CodeAssembler::isolate(&raw const (*this).base.base_code_assembler));
        {
            rt::temp!(t, function_7<u8, i32>);
            Self::dispatch_typed_array_by_elements_kind(this, TNode::<Word32T>::from_t_node_int32_t(elements_kind), {
                <function_7<u8, i32>>::construct::<GetTypedArrayElementsInfoClosure>(
                    t.p(),
                    GetTypedArrayElementsInfoClosure { var_size_log2, this_: this },
                );
                t.live()
            });
        }
        TorqueStructTypedArrayElementsInfo {
            size_log2: TypedCodeAssemblerVariable::<UintPtrT>::value(var_size_log2),
            kind: elements_kind,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetTypedArrayElementsInfoClosure {
    pub var_size_log2: *mut TypedCodeAssemblerVariable<UintPtrT>,
    pub this_: *mut TypedArrayBuiltinsAssembler,
}

impl GetTypedArrayElementsInfoClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, kind: ElementsKind, size: i32, typed_array_fun_index: i32) {
        TypedCodeAssemblerVariable::<UintPtrT>::assign(
            (*this).var_size_log2,
            CodeAssembler::uint_ptr_constant(
                &raw mut (*(*this).this_).base.base_code_assembler,
                elements_kind_to_shift_size(kind) as usize,
            ),
        );
    }
}

impl Call<ElementsKind, i32, i32> for GetTypedArrayElementsInfoClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, kind: ElementsKind, size: i32, typed_array_fun_index: i32) {
        GetTypedArrayElementsInfoClosure::call(this, kind, size, typed_array_fun_index)
    }
}

impl TypedArrayBuiltinsAssembler {
    pub unsafe fn get_default_constructor(
        this: *mut Self,
        context: TNode<Context>,
        exemplar: TNode<JSTypedArray>,
    ) -> TNode<JSFunction> {
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            context_slot = TypedCodeAssemblerVariable::<IntPtrT>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        let elements_kind = CodeStubAssembler::load_elements_kind(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_js_typed_array(exemplar),
        );
        {
            rt::temp!(t, function_7<u8, i32>);
            Self::dispatch_typed_array_by_elements_kind(this, TNode::<Word32T>::from_t_node_int32_t(elements_kind), {
                <function_7<u8, i32>>::construct::<GetDefaultConstructorClosure>(
                    t.p(),
                    GetDefaultConstructorClosure { context_slot, this_: this },
                );
                t.live()
            });
        }
        <CodeAssemblerCheckedNode<Object, true>>::to_js_function_t_node(&mut CodeAssembler::cast_t_node::<Object>(
            &raw mut (*this).base.base_code_assembler,
            TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                TNode::<Context>::from_t_node_native_context(CodeStubAssembler::load_native_context(
                    this as *mut CodeStubAssembler,
                    context,
                )),
                TypedCodeAssemblerVariable::<IntPtrT>::value(context_slot),
            ),
            rt::EMPTY.as_ptr(),
        ))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetDefaultConstructorClosure {
    pub context_slot: *mut TypedCodeAssemblerVariable<IntPtrT>,
    pub this_: *mut TypedArrayBuiltinsAssembler,
}

impl GetDefaultConstructorClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, el_kind: ElementsKind, size: i32, typed_array_function_index: i32) {
        TypedCodeAssemblerVariable::<IntPtrT>::assign(
            (*this).context_slot,
            CodeAssembler::int_ptr_constant(
                &raw mut (*(*this).this_).base.base_code_assembler,
                typed_array_function_index as isize,
            ),
        );
    }
}

impl Call<ElementsKind, i32, i32> for GetDefaultConstructorClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, el_kind: ElementsKind, size: i32, typed_array_function_index: i32) {
        GetDefaultConstructorClosure::call(this, el_kind, size, typed_array_function_index)
    }
}

impl TypedArrayBuiltinsAssembler {
    /// Implements `ValidateTypedArray` except the
    /// `IsTypedArrayOutOfBounds(taRecord)` check. Useful if later code already
    /// does that validation. https://tc39.es/ecma262/#sec-validatetypedarray
    pub unsafe fn partially_validate_typed_array_maybe_oob(
        this: *mut Self,
        context: TNode<Context>,
        obj: TNode<Object>,
        method_name: *const i8,
        access_mode: TypedArrayAccessMode,
    ) -> TNode<JSTypedArray> {
        rt::object!(
            success = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            fail = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        // If it is not a typed array, throw
        CodeStubAssembler::throw_if_not_js_typed_array(this as *mut CodeStubAssembler, context, obj, fail, method_name);
        // If the typed array's buffer is detached or immutable, throw
        let buffer = CodeStubAssembler::load_js_array_buffer_view_buffer(
            this as *mut CodeStubAssembler,
            <CodeAssemblerCheckedNode<Object, true>>::to_js_array_buffer_view_t_node(
                &mut CodeAssembler::cast_t_node::<Object>(
                    &raw mut (*this).base.base_code_assembler,
                    obj,
                    rt::EMPTY.as_ptr(),
                ),
            ),
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(TorqueGeneratedExportedMacrosAssembler::IsDetachedBuffer(
                &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                buffer,
            )),
            fail,
            GotoHint::None,
        );
        if matches!(access_mode, TypedArrayAccessMode::Write) {
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(TorqueGeneratedExportedMacrosAssembler::IsImmutableArrayBuffer(
                    &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                    buffer,
                )),
                fail,
                GotoHint::None,
            );
        }
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, success);
        bind!(this, fail);
        if matches!(access_mode, TypedArrayAccessMode::Write) {
            CodeStubAssembler::throw_type_error(
                this as *mut CodeStubAssembler,
                context,
                MessageTemplate::TypedArrayValidateWriteErrorOperation,
                method_name,
                std::ptr::null::<i8>(),
            );
        } else {
            CodeStubAssembler::throw_type_error(
                this as *mut CodeStubAssembler,
                context,
                MessageTemplate::TypedArrayValidateErrorOperation,
                method_name,
                std::ptr::null::<i8>(),
            );
        }
        bind!(this, success);
        // Does not check for OOB since the clients of this function do that already.

        <CodeAssemblerCheckedNode<Object, true>>::to_js_typed_array_t_node(&mut CodeAssembler::cast_t_node::<Object>(
            &raw mut (*this).base.base_code_assembler,
            obj,
            rt::EMPTY.as_ptr(),
        ))
    }

    /// Implements `ValidateTypedArray` and also returns the length.
    /// https://tc39.es/ecma262/#sec-validatetypedarray
    pub unsafe fn validate_typed_array_and_get_length(
        this: *mut Self,
        context: TNode<Context>,
        obj: TNode<Object>,
        method_name: *const i8,
        access_mode: TypedArrayAccessMode,
    ) -> TNode<UintPtrT> {
        rt::object!(
            success = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            fail = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        // If it is not a typed array, throw
        CodeStubAssembler::throw_if_not_js_typed_array(this as *mut CodeStubAssembler, context, obj, fail, method_name);
        let length = CodeStubAssembler::load_js_typed_array_length_and_validate(
            this as *mut CodeStubAssembler,
            <CodeAssemblerCheckedNode<Object, true>>::to_js_typed_array_t_node(
                &mut CodeAssembler::cast_t_node::<Object>(
                    &raw mut (*this).base.base_code_assembler,
                    obj,
                    rt::EMPTY.as_ptr(),
                ),
            ),
            access_mode,
            fail,
            optional::<TNode<Int32T>>::from_nullopt_t(NULLOPT),
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, success);
        bind!(this, fail);
        if matches!(access_mode, TypedArrayAccessMode::Write) {
            CodeStubAssembler::throw_type_error(
                this as *mut CodeStubAssembler,
                context,
                MessageTemplate::TypedArrayValidateWriteErrorOperation,
                method_name,
                std::ptr::null::<i8>(),
            );
        } else {
            CodeStubAssembler::throw_type_error(
                this as *mut CodeStubAssembler,
                context,
                MessageTemplate::TypedArrayValidateErrorOperation,
                method_name,
                std::ptr::null::<i8>(),
            );
        }
        bind!(this, success);
        length
    }

    pub unsafe fn call_c_memmove(
        this: *mut Self,
        dest_ptr: TNode<RawPtrT>,
        src_ptr: TNode<RawPtrT>,
        byte_length: TNode<UintPtrT>,
    ) {
        let memmove = CodeAssembler::external_constant(
            &raw mut (*this).base.base_code_assembler,
            ExternalReference::libc_memmove_function(),
        );
        CodeAssembler::call_c_function::<RawPtrT, RawPtrT, UintPtrT>(
            &raw mut (*this).base.base_code_assembler,
            memmove.to_node_ptr(),
            optional::<MachineType>::from_v(MachineType::AnyTagged()),
            make_pair::<MachineType, TNode<RawPtrT>>(MachineType::Pointer(), dest_ptr),
            make_pair::<MachineType, TNode<RawPtrT>>(MachineType::Pointer(), src_ptr),
            make_pair::<MachineType, TNode<UintPtrT>>(MachineType::UintPtr(), byte_length),
        );
    }

    pub unsafe fn call_c_relaxed_memmove(
        this: *mut Self,
        dest_ptr: TNode<RawPtrT>,
        src_ptr: TNode<RawPtrT>,
        byte_length: TNode<UintPtrT>,
    ) {
        let memmove = CodeAssembler::external_constant(
            &raw mut (*this).base.base_code_assembler,
            ExternalReference::relaxed_memmove_function(),
        );
        CodeAssembler::call_c_function::<RawPtrT, RawPtrT, UintPtrT>(
            &raw mut (*this).base.base_code_assembler,
            memmove.to_node_ptr(),
            optional::<MachineType>::from_v(MachineType::AnyTagged()),
            make_pair::<MachineType, TNode<RawPtrT>>(MachineType::Pointer(), dest_ptr),
            make_pair::<MachineType, TNode<RawPtrT>>(MachineType::Pointer(), src_ptr),
            make_pair::<MachineType, TNode<UintPtrT>>(MachineType::UintPtr(), byte_length),
        );
    }

    pub unsafe fn call_c_memcpy(
        this: *mut Self,
        dest_ptr: TNode<RawPtrT>,
        src_ptr: TNode<RawPtrT>,
        byte_length: TNode<UintPtrT>,
    ) {
        let memcpy = CodeAssembler::external_constant(
            &raw mut (*this).base.base_code_assembler,
            ExternalReference::libc_memcpy_function(),
        );
        CodeAssembler::call_c_function::<RawPtrT, RawPtrT, UintPtrT>(
            &raw mut (*this).base.base_code_assembler,
            memcpy.to_node_ptr(),
            optional::<MachineType>::from_v(MachineType::AnyTagged()),
            make_pair::<MachineType, TNode<RawPtrT>>(MachineType::Pointer(), dest_ptr),
            make_pair::<MachineType, TNode<RawPtrT>>(MachineType::Pointer(), src_ptr),
            make_pair::<MachineType, TNode<UintPtrT>>(MachineType::UintPtr(), byte_length),
        );
    }

    pub unsafe fn call_c_relaxed_memcpy(
        this: *mut Self,
        dest_ptr: TNode<RawPtrT>,
        src_ptr: TNode<RawPtrT>,
        byte_length: TNode<UintPtrT>,
    ) {
        let relaxed_memcpy = CodeAssembler::external_constant(
            &raw mut (*this).base.base_code_assembler,
            ExternalReference::relaxed_memcpy_function(),
        );
        CodeAssembler::call_c_function::<RawPtrT, RawPtrT, UintPtrT>(
            &raw mut (*this).base.base_code_assembler,
            relaxed_memcpy.to_node_ptr(),
            optional::<MachineType>::from_v(MachineType::AnyTagged()),
            make_pair::<MachineType, TNode<RawPtrT>>(MachineType::Pointer(), dest_ptr),
            make_pair::<MachineType, TNode<RawPtrT>>(MachineType::Pointer(), src_ptr),
            make_pair::<MachineType, TNode<UintPtrT>>(MachineType::UintPtr(), byte_length),
        );
    }

    pub unsafe fn call_c_memset(
        this: *mut Self,
        dest_ptr: TNode<RawPtrT>,
        value: TNode<IntPtrT>,
        length: TNode<UintPtrT>,
    ) {
        let memset = CodeAssembler::external_constant(
            &raw mut (*this).base.base_code_assembler,
            ExternalReference::libc_memset_function(),
        );
        CodeAssembler::call_c_function::<RawPtrT, IntPtrT, UintPtrT>(
            &raw mut (*this).base.base_code_assembler,
            memset.to_node_ptr(),
            optional::<MachineType>::from_v(MachineType::AnyTagged()),
            make_pair::<MachineType, TNode<RawPtrT>>(MachineType::Pointer(), dest_ptr),
            make_pair::<MachineType, TNode<IntPtrT>>(MachineType::IntPtr(), value),
            make_pair::<MachineType, TNode<UintPtrT>>(MachineType::UintPtr(), length),
        );
    }

    pub unsafe fn call_c_copy_fast_number_js_array_elements_to_typed_array(
        this: *mut Self,
        context: TNode<Context>,
        source: TNode<JSArray>,
        dest: TNode<JSTypedArray>,
        source_length: TNode<UintPtrT>,
        offset: TNode<UintPtrT>,
    ) {
        let f = CodeAssembler::external_constant(
            &raw mut (*this).base.base_code_assembler,
            ExternalReference::copy_fast_number_jsarray_elements_to_typed_array(),
        );
        CodeAssembler::call_c_function_machine_type_pair_node::<Context, JSArray, JSTypedArray, UintPtrT, UintPtrT>(
            &raw mut (*this).base.base_code_assembler,
            f.to_node_ptr(),
            optional::<MachineType>::from_v(MachineType::AnyTagged()),
            make_pair::<MachineType, TNode<Context>>(MachineType::AnyTagged(), context),
            make_pair::<MachineType, TNode<JSArray>>(MachineType::AnyTagged(), source),
            make_pair::<MachineType, TNode<JSTypedArray>>(MachineType::AnyTagged(), dest),
            make_pair::<MachineType, TNode<UintPtrT>>(MachineType::UintPtr(), source_length),
            make_pair::<MachineType, TNode<UintPtrT>>(MachineType::UintPtr(), offset),
        );
    }

    pub unsafe fn call_c_copy_typed_array_elements_to_typed_array(
        this: *mut Self,
        source: TNode<JSTypedArray>,
        dest: TNode<JSTypedArray>,
        source_length: TNode<UintPtrT>,
        offset: TNode<UintPtrT>,
    ) {
        let f = CodeAssembler::external_constant(
            &raw mut (*this).base.base_code_assembler,
            ExternalReference::copy_typed_array_elements_to_typed_array(),
        );
        CodeAssembler::call_c_function_machine_type_pair_machine_type_optional::<
            JSTypedArray,
            JSTypedArray,
            UintPtrT,
            UintPtrT,
        >(
            &raw mut (*this).base.base_code_assembler,
            f.to_node_ptr(),
            optional::<MachineType>::from_v(MachineType::AnyTagged()),
            make_pair::<MachineType, TNode<JSTypedArray>>(MachineType::AnyTagged(), source),
            make_pair::<MachineType, TNode<JSTypedArray>>(MachineType::AnyTagged(), dest),
            make_pair::<MachineType, TNode<UintPtrT>>(MachineType::UintPtr(), source_length),
            make_pair::<MachineType, TNode<UintPtrT>>(MachineType::UintPtr(), offset),
        );
    }

    pub unsafe fn call_c_copy_typed_array_elements_slice(
        this: *mut Self,
        source: TNode<JSTypedArray>,
        dest: TNode<JSTypedArray>,
        start: TNode<UintPtrT>,
        end: TNode<UintPtrT>,
    ) {
        let f = CodeAssembler::external_constant(
            &raw mut (*this).base.base_code_assembler,
            ExternalReference::copy_typed_array_elements_slice(),
        );
        CodeAssembler::call_c_function_machine_type_pair_machine_type_optional::<
            JSTypedArray,
            JSTypedArray,
            UintPtrT,
            UintPtrT,
        >(
            &raw mut (*this).base.base_code_assembler,
            f.to_node_ptr(),
            optional::<MachineType>::from_v(MachineType::AnyTagged()),
            make_pair::<MachineType, TNode<JSTypedArray>>(MachineType::AnyTagged(), source),
            make_pair::<MachineType, TNode<JSTypedArray>>(MachineType::AnyTagged(), dest),
            make_pair::<MachineType, TNode<UintPtrT>>(MachineType::UintPtr(), start),
            make_pair::<MachineType, TNode<UintPtrT>>(MachineType::UintPtr(), end),
        );
    }

    pub unsafe fn dispatch_typed_array_by_elements_kind(
        this: *mut Self,
        elements_kind: TNode<Word32T>,
        case_function: *const function_7<u8, i32>,
    ) {
        rt::object!(
            next = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_unknown_type = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        let mut elements_kinds: [i32; 24] = [
            ElementsKind::UINT8_ELEMENTS as i32,
            ElementsKind::INT8_ELEMENTS as i32,
            ElementsKind::UINT16_ELEMENTS as i32,
            ElementsKind::INT16_ELEMENTS as i32,
            ElementsKind::UINT32_ELEMENTS as i32,
            ElementsKind::INT32_ELEMENTS as i32,
            ElementsKind::BIGUINT64_ELEMENTS as i32,
            ElementsKind::BIGINT64_ELEMENTS as i32,
            ElementsKind::UINT8_CLAMPED_ELEMENTS as i32,
            ElementsKind::FLOAT32_ELEMENTS as i32,
            ElementsKind::FLOAT64_ELEMENTS as i32,
            ElementsKind::FLOAT16_ELEMENTS as i32,
            ElementsKind::RAB_GSAB_UINT8_ELEMENTS as i32,
            ElementsKind::RAB_GSAB_INT8_ELEMENTS as i32,
            ElementsKind::RAB_GSAB_UINT16_ELEMENTS as i32,
            ElementsKind::RAB_GSAB_INT16_ELEMENTS as i32,
            ElementsKind::RAB_GSAB_UINT32_ELEMENTS as i32,
            ElementsKind::RAB_GSAB_INT32_ELEMENTS as i32,
            ElementsKind::RAB_GSAB_BIGUINT64_ELEMENTS as i32,
            ElementsKind::RAB_GSAB_BIGINT64_ELEMENTS as i32,
            ElementsKind::RAB_GSAB_UINT8_CLAMPED_ELEMENTS as i32,
            ElementsKind::RAB_GSAB_FLOAT32_ELEMENTS as i32,
            ElementsKind::RAB_GSAB_FLOAT64_ELEMENTS as i32,
            ElementsKind::RAB_GSAB_FLOAT16_ELEMENTS as i32,
        ];
        rt::object!(
            if_uint8array = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_int8array = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_uint16array = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_int16array = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_uint32array = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_int32array = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_biguint64array = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_bigint64array = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_uint8_clampedarray = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_float32array = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_float64array = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_float16array = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_rab_gsab_uint8array = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_rab_gsab_int8array = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_rab_gsab_uint16array = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_rab_gsab_int16array = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_rab_gsab_uint32array = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_rab_gsab_int32array = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_rab_gsab_biguint64array = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_rab_gsab_bigint64array = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_rab_gsab_uint8_clampedarray = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_rab_gsab_float32array = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_rab_gsab_float64array = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_rab_gsab_float16array = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        let mut elements_kind_labels: [*mut CodeAssemblerLabel; 24] = [
            if_uint8array,
            if_int8array,
            if_uint16array,
            if_int16array,
            if_uint32array,
            if_int32array,
            if_biguint64array,
            if_bigint64array,
            if_uint8_clampedarray,
            if_float32array,
            if_float64array,
            if_float16array,
            if_rab_gsab_uint8array,
            if_rab_gsab_int8array,
            if_rab_gsab_uint16array,
            if_rab_gsab_int16array,
            if_rab_gsab_uint32array,
            if_rab_gsab_int32array,
            if_rab_gsab_biguint64array,
            if_rab_gsab_bigint64array,
            if_rab_gsab_uint8_clampedarray,
            if_rab_gsab_float32array,
            if_rab_gsab_float64array,
            if_rab_gsab_float16array,
        ];
        CodeAssembler::switch_i32(
            &raw mut (*this).base.base_code_assembler,
            elements_kind.to_node_ptr(),
            if_unknown_type,
            &raw mut elements_kinds as *const i32,
            &raw mut elements_kind_labels as *mut *mut CodeAssemblerLabel,
            arraysize!(elements_kinds),
        );
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, if_uint8array);
        <function_7<u8, i32>>::call_elements_kind(
            case_function,
            ElementsKind::UINT8_ELEMENTS,
            size_of::<u8>() as i32,
            ContextField::UINT8_ARRAY_FUN_INDEX as i32,
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, if_int8array);
        <function_7<u8, i32>>::call_elements_kind(
            case_function,
            ElementsKind::INT8_ELEMENTS,
            size_of::<i8>() as i32,
            ContextField::INT8_ARRAY_FUN_INDEX as i32,
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, if_uint16array);
        <function_7<u8, i32>>::call_elements_kind(
            case_function,
            ElementsKind::UINT16_ELEMENTS,
            size_of::<u16>() as i32,
            ContextField::UINT16_ARRAY_FUN_INDEX as i32,
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, if_int16array);
        <function_7<u8, i32>>::call_elements_kind(
            case_function,
            ElementsKind::INT16_ELEMENTS,
            size_of::<i16>() as i32,
            ContextField::INT16_ARRAY_FUN_INDEX as i32,
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, if_uint32array);
        <function_7<u8, i32>>::call_elements_kind(
            case_function,
            ElementsKind::UINT32_ELEMENTS,
            size_of::<u32>() as i32,
            ContextField::UINT32_ARRAY_FUN_INDEX as i32,
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, if_int32array);
        <function_7<u8, i32>>::call_elements_kind(
            case_function,
            ElementsKind::INT32_ELEMENTS,
            size_of::<i32>() as i32,
            ContextField::INT32_ARRAY_FUN_INDEX as i32,
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, if_biguint64array);
        <function_7<u8, i32>>::call_elements_kind(
            case_function,
            ElementsKind::BIGUINT64_ELEMENTS,
            size_of::<usize>() as i32,
            ContextField::BIGUINT64_ARRAY_FUN_INDEX as i32,
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, if_bigint64array);
        <function_7<u8, i32>>::call_elements_kind(
            case_function,
            ElementsKind::BIGINT64_ELEMENTS,
            size_of::<isize>() as i32,
            ContextField::BIGINT64_ARRAY_FUN_INDEX as i32,
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, if_uint8_clampedarray);
        <function_7<u8, i32>>::call_elements_kind(
            case_function,
            ElementsKind::UINT8_CLAMPED_ELEMENTS,
            size_of::<u8>() as i32,
            ContextField::UINT8_CLAMPED_ARRAY_FUN_INDEX as i32,
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, if_float32array);
        <function_7<u8, i32>>::call_elements_kind(
            case_function,
            ElementsKind::FLOAT32_ELEMENTS,
            size_of::<f32>() as i32,
            ContextField::FLOAT32_ARRAY_FUN_INDEX as i32,
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, if_float64array);
        <function_7<u8, i32>>::call_elements_kind(
            case_function,
            ElementsKind::FLOAT64_ELEMENTS,
            size_of::<f64>() as i32,
            ContextField::FLOAT64_ARRAY_FUN_INDEX as i32,
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, if_float16array);
        <function_7<u8, i32>>::call_elements_kind(
            case_function,
            ElementsKind::FLOAT16_ELEMENTS,
            size_of::<u16>() as i32,
            ContextField::FLOAT16_ARRAY_FUN_INDEX as i32,
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, if_rab_gsab_uint8array);
        <function_7<u8, i32>>::call_elements_kind(
            case_function,
            ElementsKind::RAB_GSAB_UINT8_ELEMENTS,
            size_of::<u8>() as i32,
            ContextField::UINT8_ARRAY_FUN_INDEX as i32,
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, if_rab_gsab_int8array);
        <function_7<u8, i32>>::call_elements_kind(
            case_function,
            ElementsKind::RAB_GSAB_INT8_ELEMENTS,
            size_of::<i8>() as i32,
            ContextField::INT8_ARRAY_FUN_INDEX as i32,
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, if_rab_gsab_uint16array);
        <function_7<u8, i32>>::call_elements_kind(
            case_function,
            ElementsKind::RAB_GSAB_UINT16_ELEMENTS,
            size_of::<u16>() as i32,
            ContextField::UINT16_ARRAY_FUN_INDEX as i32,
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, if_rab_gsab_int16array);
        <function_7<u8, i32>>::call_elements_kind(
            case_function,
            ElementsKind::RAB_GSAB_INT16_ELEMENTS,
            size_of::<i16>() as i32,
            ContextField::INT16_ARRAY_FUN_INDEX as i32,
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, if_rab_gsab_uint32array);
        <function_7<u8, i32>>::call_elements_kind(
            case_function,
            ElementsKind::RAB_GSAB_UINT32_ELEMENTS,
            size_of::<u32>() as i32,
            ContextField::UINT32_ARRAY_FUN_INDEX as i32,
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, if_rab_gsab_int32array);
        <function_7<u8, i32>>::call_elements_kind(
            case_function,
            ElementsKind::RAB_GSAB_INT32_ELEMENTS,
            size_of::<i32>() as i32,
            ContextField::INT32_ARRAY_FUN_INDEX as i32,
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, if_rab_gsab_biguint64array);
        <function_7<u8, i32>>::call_elements_kind(
            case_function,
            ElementsKind::RAB_GSAB_BIGUINT64_ELEMENTS,
            size_of::<usize>() as i32,
            ContextField::BIGUINT64_ARRAY_FUN_INDEX as i32,
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, if_rab_gsab_bigint64array);
        <function_7<u8, i32>>::call_elements_kind(
            case_function,
            ElementsKind::RAB_GSAB_BIGINT64_ELEMENTS,
            size_of::<isize>() as i32,
            ContextField::BIGINT64_ARRAY_FUN_INDEX as i32,
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, if_rab_gsab_uint8_clampedarray);
        <function_7<u8, i32>>::call_elements_kind(
            case_function,
            ElementsKind::RAB_GSAB_UINT8_CLAMPED_ELEMENTS,
            size_of::<u8>() as i32,
            ContextField::UINT8_CLAMPED_ARRAY_FUN_INDEX as i32,
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, if_rab_gsab_float32array);
        <function_7<u8, i32>>::call_elements_kind(
            case_function,
            ElementsKind::RAB_GSAB_FLOAT32_ELEMENTS,
            size_of::<f32>() as i32,
            ContextField::FLOAT32_ARRAY_FUN_INDEX as i32,
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, if_rab_gsab_float64array);
        <function_7<u8, i32>>::call_elements_kind(
            case_function,
            ElementsKind::RAB_GSAB_FLOAT64_ELEMENTS,
            size_of::<f64>() as i32,
            ContextField::FLOAT64_ARRAY_FUN_INDEX as i32,
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, if_rab_gsab_float16array);
        <function_7<u8, i32>>::call_elements_kind(
            case_function,
            ElementsKind::RAB_GSAB_FLOAT16_ELEMENTS,
            size_of::<u16>() as i32,
            ContextField::FLOAT16_ARRAY_FUN_INDEX as i32,
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
        bind!(this, if_unknown_type);
        CodeAssembler::unreachable(&raw mut (*this).base.base_code_assembler);
        bind!(this, next);
    }

    pub unsafe fn set_js_typed_array_on_heap_data_ptr(
        this: *mut Self,
        holder: TNode<JSTypedArray>,
        base: TNode<ByteArray>,
        mut offset: TNode<UintPtrT>,
    ) {
        offset = CodeAssembler::uint_ptr_add(
            &raw mut (*this).base.base_code_assembler,
            CodeAssembler::uint_ptr_constant(
                &raw mut (*this).base.base_code_assembler,
                ByteArray::offset_of_data_start().wrapping_sub(HEAP_OBJECT_TAG) as usize,
            ),
            offset,
        );
        let full_base = CodeAssembler::signed_word_t(
            &raw mut (*this).base.base_code_assembler,
            TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::bitcast_tagged_to_word(
                &raw mut (*this).base.base_code_assembler,
                TNode::<Object>::from_t_node_byte_array(base),
            )),
        );
        let compressed_base = CodeStubAssembler::truncate_int_ptr_to_int32(this as *mut CodeStubAssembler, full_base);
        // TODO(v8:9706): Add a way to directly use ROOT_REGISTER value.
        let ptr_compr_cage_base = CodeAssembler::int_ptr_sub(
            &raw mut (*this).base.base_code_assembler,
            full_base,
            CodeAssembler::signed_word_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<WordT>::from_t_node_uint_ptr_t(CodeAssembler::change_uint32_to_word(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<Word32T>::from_t_node_int32_t(compressed_base),
                )),
            ),
        );
        // Add JSTypedArray::external_pointer_compensation_for_on_heap_array() to offset.
        // See JSTypedArray::init_on_heap_data_ptr_after_deserialization().
        offset = CodeAssembler::unsigned_word_t(
            &raw mut (*this).base.base_code_assembler,
            CodeAssembler::int_ptr_add_word_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<WordT>::from_t_node_uint_ptr_t(offset),
                TNode::<WordT>::from_t_node_int_ptr_t(ptr_compr_cage_base),
            ),
        );
        TorqueGeneratedExportedMacrosAssembler::StoreJSTypedArrayBasePointer(
            &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
            holder,
            TNodeByteArraySmi::from_t_node_byte_array(base),
        );
        CodeStubAssembler::store_js_typed_array_external_pointer_ptr(
            this as *mut CodeStubAssembler,
            holder,
            CodeAssembler::reinterpret_cast::<RawPtrT>(&raw mut (*this).base.base_code_assembler, offset.to_node_ptr()),
        );
    }

    pub unsafe fn set_js_typed_array_off_heap_data_ptr(
        this: *mut Self,
        holder: TNode<JSTypedArray>,
        mut base: TNode<RawPtrT>,
        offset: TNode<UintPtrT>,
    ) {
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<
            Smi,
            { MachineRepresentationOf::<Smi>::VALUE as u8 },
        >(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_js_typed_array(holder),
            offset_of!(JSTypedArray, base_pointer) as i32,
            CodeAssembler::smi_constant_i32(&raw mut (*this).base.base_code_assembler, 0),
        );
        base = CodeAssembler::raw_ptr_add(
            &raw mut (*this).base.base_code_assembler,
            base,
            CodeAssembler::signed_word_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<WordT>::from_t_node_uint_ptr_t(offset),
            ),
        );
        CodeStubAssembler::store_js_typed_array_external_pointer_ptr(this as *mut CodeStubAssembler, holder, base);
    }

    pub unsafe fn store_js_typed_array_element_from_numeric(
        this: *mut Self,
        context: TNode<Context>,
        typed_array: TNode<JSTypedArray>,
        index: TNode<UintPtrT>,
        value: TNode<UnionHeapNumberBigInt_4>,
        elements_kind: ElementsKind,
    ) {
        let data_ptr = CodeStubAssembler::load_js_typed_array_data_ptr(this as *mut CodeStubAssembler, typed_array);
        match elements_kind {
            ElementsKind::UINT8_ELEMENTS
            | ElementsKind::UINT8_CLAMPED_ELEMENTS
            | ElementsKind::INT8_ELEMENTS
            | ElementsKind::UINT16_ELEMENTS
            | ElementsKind::INT16_ELEMENTS => {
                CodeStubAssembler::store_element_raw_ptr_t::<UintPtrT, Int32T>(
                    this as *mut CodeStubAssembler,
                    data_ptr,
                    elements_kind,
                    index,
                    CodeStubAssembler::smi_to_int32(
                        this as *mut CodeStubAssembler,
                        <CodeAssemblerCheckedNode<UnionHeapNumberBigInt_4, true>>::to_smi_t_node(
                            &mut CodeAssembler::cast_t_node::<UnionHeapNumberBigInt_4>(
                                &raw mut (*this).base.base_code_assembler,
                                value,
                                rt::EMPTY.as_ptr(),
                            ),
                        ),
                    ),
                );
            }
            ElementsKind::UINT32_ELEMENTS | ElementsKind::INT32_ELEMENTS => {
                CodeStubAssembler::store_element_raw_ptr_t_uint_ptr_t_word32_t(
                    this as *mut CodeStubAssembler,
                    data_ptr,
                    elements_kind,
                    index,
                    CodeStubAssembler::truncate_tagged_to_word32(
                        this as *mut CodeStubAssembler,
                        context,
                        TNode::<Object>::from_t_node_numeric(value),
                    ),
                );
            }
            ElementsKind::FLOAT16_ELEMENTS => {
                CodeStubAssembler::store_element_raw_ptr_t::<UintPtrT, Float16RawBitsT>(
                    this as *mut CodeStubAssembler,
                    data_ptr,
                    elements_kind,
                    index,
                    CodeStubAssembler::truncate_float64_to_float16(
                        this as *mut CodeStubAssembler,
                        CodeStubAssembler::load_heap_number_value(
                            this as *mut CodeStubAssembler,
                            <CodeAssemblerCheckedNode<UnionHeapNumberBigInt_4, true>>::to_heap_object_t_node(
                                &mut CodeAssembler::cast_t_node::<UnionHeapNumberBigInt_4>(
                                    &raw mut (*this).base.base_code_assembler,
                                    value,
                                    rt::EMPTY.as_ptr(),
                                ),
                            ),
                        ),
                    ),
                );
            }
            ElementsKind::FLOAT32_ELEMENTS => {
                CodeStubAssembler::store_element_raw_ptr_t::<UintPtrT, Float32T>(
                    this as *mut CodeStubAssembler,
                    data_ptr,
                    elements_kind,
                    index,
                    CodeAssembler::truncate_float64_to_float32(
                        &raw mut (*this).base.base_code_assembler,
                        CodeStubAssembler::load_heap_number_value(
                            this as *mut CodeStubAssembler,
                            <CodeAssemblerCheckedNode<UnionHeapNumberBigInt_4, true>>::to_heap_object_t_node(
                                &mut CodeAssembler::cast_t_node::<UnionHeapNumberBigInt_4>(
                                    &raw mut (*this).base.base_code_assembler,
                                    value,
                                    rt::EMPTY.as_ptr(),
                                ),
                            ),
                        ),
                    ),
                );
            }
            ElementsKind::FLOAT64_ELEMENTS => {
                CodeStubAssembler::store_element_raw_ptr_t::<UintPtrT, Float64T>(
                    this as *mut CodeStubAssembler,
                    data_ptr,
                    elements_kind,
                    index,
                    CodeStubAssembler::load_heap_number_value(
                        this as *mut CodeStubAssembler,
                        <CodeAssemblerCheckedNode<UnionHeapNumberBigInt_4, true>>::to_heap_object_t_node(
                            &mut CodeAssembler::cast_t_node::<UnionHeapNumberBigInt_4>(
                                &raw mut (*this).base.base_code_assembler,
                                value,
                                rt::EMPTY.as_ptr(),
                            ),
                        ),
                    ),
                );
            }
            ElementsKind::BIGUINT64_ELEMENTS | ElementsKind::BIGINT64_ELEMENTS => {
                CodeStubAssembler::store_element_raw_ptr_t_uint_ptr_t_bigint(
                    this as *mut CodeStubAssembler,
                    data_ptr,
                    elements_kind,
                    index,
                    CodeAssembler::unchecked_cast_t_node::<UnionHeapNumberBigInt_4, BigInt>(
                        &raw mut (*this).base.base_code_assembler,
                        value,
                    ),
                );
            }
            _ => {
                unreachable!();
            }
        }
    }

    pub unsafe fn store_js_typed_array_element_from_prepared_value<TValue: Copy>(
        this: *mut Self,
        context: TNode<Context>,
        typed_array: TNode<JSTypedArray>,
        index: TNode<UintPtrT>,
        prepared_value: TNode<TValue>,
        elements_kind: ElementsKind,
        if_detached_or_immutable_or_out_of_bounds: *mut CodeAssemblerLabel,
    ) where
        CodeStubAssembler: StoreElement<UintPtrT, TValue>,
    {
        // ToNumber/ToBigInt (or other functions called by the upper level) may
        // execute JavaScript code, which could detach the TypedArray's buffer or make
        // the TypedArray out of bounds.
        let length = CodeStubAssembler::load_js_typed_array_length_and_validate(
            this as *mut CodeStubAssembler,
            typed_array,
            TypedArrayAccessMode::Write,
            if_detached_or_immutable_or_out_of_bounds,
            optional::<TNode<Int32T>>::from_v(CodeAssembler::int32_constant(
                &raw mut (*this).base.base_code_assembler,
                elements_kind as i32,
            )),
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::uint_ptr_greater_than_or_equal(
                &raw mut (*this).base.base_code_assembler,
                TNode::<WordT>::from_t_node_uint_ptr_t(index),
                TNode::<WordT>::from_t_node_uint_ptr_t(length),
            )),
            if_detached_or_immutable_or_out_of_bounds,
            GotoHint::None,
        );
        let data_ptr = CodeStubAssembler::load_js_typed_array_data_ptr(this as *mut CodeStubAssembler, typed_array);
        <CodeStubAssembler as StoreElement<UintPtrT, TValue>>::store_element(
            this as *mut CodeStubAssembler,
            data_ptr,
            elements_kind,
            index,
            prepared_value,
        );
    }

    pub unsafe fn store_js_typed_array_element_from_tagged(
        this: *mut Self,
        context: TNode<Context>,
        typed_array: TNode<JSTypedArray>,
        index: TNode<UintPtrT>,
        value: TNode<Object>,
        elements_kind: ElementsKind,
        if_detached_or_immutable_or_out_of_bounds: *mut CodeAssemblerLabel,
    ) {
        match elements_kind {
            ElementsKind::UINT8_ELEMENTS
            | ElementsKind::INT8_ELEMENTS
            | ElementsKind::UINT16_ELEMENTS
            | ElementsKind::INT16_ELEMENTS
            | ElementsKind::UINT32_ELEMENTS
            | ElementsKind::INT32_ELEMENTS
            | ElementsKind::UINT8_CLAMPED_ELEMENTS => {
                let prepared_value = CodeStubAssembler::prepare_value_for_write_to_typed_array(
                    this as *mut CodeStubAssembler,
                    value,
                    elements_kind,
                    context,
                );
                Self::store_js_typed_array_element_from_prepared_value::<Word32T>(
                    this,
                    context,
                    typed_array,
                    index,
                    prepared_value,
                    elements_kind,
                    if_detached_or_immutable_or_out_of_bounds,
                );
            }
            ElementsKind::FLOAT16_ELEMENTS => {
                let prepared_value = CodeStubAssembler::prepare_value_for_write_to_typed_array_float16_raw_bits_t(
                    this as *mut CodeStubAssembler,
                    value,
                    elements_kind,
                    context,
                );
                Self::store_js_typed_array_element_from_prepared_value::<Float16RawBitsT>(
                    this,
                    context,
                    typed_array,
                    index,
                    prepared_value,
                    elements_kind,
                    if_detached_or_immutable_or_out_of_bounds,
                );
            }
            ElementsKind::FLOAT32_ELEMENTS => {
                let prepared_value = CodeStubAssembler::prepare_value_for_write_to_typed_array_float32_t(
                    this as *mut CodeStubAssembler,
                    value,
                    elements_kind,
                    context,
                );
                Self::store_js_typed_array_element_from_prepared_value::<Float32T>(
                    this,
                    context,
                    typed_array,
                    index,
                    prepared_value,
                    elements_kind,
                    if_detached_or_immutable_or_out_of_bounds,
                );
            }
            ElementsKind::FLOAT64_ELEMENTS => {
                let prepared_value = CodeStubAssembler::prepare_value_for_write_to_typed_array_float64_t(
                    this as *mut CodeStubAssembler,
                    value,
                    elements_kind,
                    context,
                );
                Self::store_js_typed_array_element_from_prepared_value::<Float64T>(
                    this,
                    context,
                    typed_array,
                    index,
                    prepared_value,
                    elements_kind,
                    if_detached_or_immutable_or_out_of_bounds,
                );
            }
            ElementsKind::BIGINT64_ELEMENTS | ElementsKind::BIGUINT64_ELEMENTS => {
                let prepared_value = CodeStubAssembler::prepare_value_for_write_to_typed_array_bigint(
                    this as *mut CodeStubAssembler,
                    value,
                    elements_kind,
                    context,
                );
                Self::store_js_typed_array_element_from_prepared_value::<BigInt>(
                    this,
                    context,
                    typed_array,
                    index,
                    prepared_value,
                    elements_kind,
                    if_detached_or_immutable_or_out_of_bounds,
                );
            }
            _ => {
                unreachable!();
            }
        }
    }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-get-%typedarray%.prototype-@@tostringtag
    pub unsafe fn TypedArrayPrototypeToStringTag(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-get-%typedarray%.prototype-@@tostringtag
        rt::object!(assembler = TypedArrayPrototypeToStringTagAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"TypedArrayPrototypeToStringTag".as_ptr(),
            c"../../src/builtins/builtins-typed-array-gen.cc".as_ptr(),
            648,
        );
        CodeStubAssembler::emit_builtin_prolog(
            &raw mut (*assembler).base.base,
            builtin::TypedArrayPrototypeToStringTag,
        );
        TypedArrayPrototypeToStringTagAssembler::generate_typed_array_prototype_to_string_tag_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedArrayPrototypeToStringTagAssembler {
    pub base: TypedArrayBuiltinsAssembler,
}

impl TypedArrayPrototypeToStringTagAssembler {
    pub unsafe fn generate_typed_array_prototype_to_string_tag_impl(this: *mut Self) {
        let receiver = Self::parameter(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_128::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1105_VALUE.p() }),
        );
        rt::object!(
            if_receiverisheapobject = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            return_undefined = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                &raw mut (*this).base.base,
                TNode::<UnionHeapObject>::from_t_node_object(receiver),
            )),
            return_undefined,
            if_receiverisheapobject,
            BranchHint::None,
        );
        // Dispatch on the elements kind, offset by
        // FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND.
        const {
            assert!(
                ElementsKind::LAST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32 + 1
                    == ElementsKind::FIRST_RAB_GSAB_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32
            )
        };
        let typed_elements_kind_count = (ElementsKind::LAST_RAB_GSAB_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32
            - ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32
            + 1) as usize;
        rt::object!(
            return_uint8array = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeStubAssembler::bind(&raw mut (*this).base.base, return_uint8array);
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_string(CodeAssembler::string_constant(
                &raw mut (*this).base.base.base_code_assembler,
                c"Uint8Array".as_ptr(),
            )),
        );
        rt::object!(
            return_int8array = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeStubAssembler::bind(&raw mut (*this).base.base, return_int8array);
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_string(CodeAssembler::string_constant(
                &raw mut (*this).base.base.base_code_assembler,
                c"Int8Array".as_ptr(),
            )),
        );
        rt::object!(
            return_uint16array = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeStubAssembler::bind(&raw mut (*this).base.base, return_uint16array);
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_string(CodeAssembler::string_constant(
                &raw mut (*this).base.base.base_code_assembler,
                c"Uint16Array".as_ptr(),
            )),
        );
        rt::object!(
            return_int16array = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeStubAssembler::bind(&raw mut (*this).base.base, return_int16array);
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_string(CodeAssembler::string_constant(
                &raw mut (*this).base.base.base_code_assembler,
                c"Int16Array".as_ptr(),
            )),
        );
        rt::object!(
            return_uint32array = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeStubAssembler::bind(&raw mut (*this).base.base, return_uint32array);
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_string(CodeAssembler::string_constant(
                &raw mut (*this).base.base.base_code_assembler,
                c"Uint32Array".as_ptr(),
            )),
        );
        rt::object!(
            return_int32array = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeStubAssembler::bind(&raw mut (*this).base.base, return_int32array);
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_string(CodeAssembler::string_constant(
                &raw mut (*this).base.base.base_code_assembler,
                c"Int32Array".as_ptr(),
            )),
        );
        rt::object!(
            return_biguint64array = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeStubAssembler::bind(&raw mut (*this).base.base, return_biguint64array);
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_string(CodeAssembler::string_constant(
                &raw mut (*this).base.base.base_code_assembler,
                c"BigUint64Array".as_ptr(),
            )),
        );
        rt::object!(
            return_bigint64array = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeStubAssembler::bind(&raw mut (*this).base.base, return_bigint64array);
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_string(CodeAssembler::string_constant(
                &raw mut (*this).base.base.base_code_assembler,
                c"BigInt64Array".as_ptr(),
            )),
        );
        rt::object!(
            return_uint8_clampedarray = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeStubAssembler::bind(&raw mut (*this).base.base, return_uint8_clampedarray);
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_string(CodeAssembler::string_constant(
                &raw mut (*this).base.base.base_code_assembler,
                c"Uint8ClampedArray".as_ptr(),
            )),
        );
        rt::object!(
            return_float32array = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeStubAssembler::bind(&raw mut (*this).base.base, return_float32array);
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_string(CodeAssembler::string_constant(
                &raw mut (*this).base.base.base_code_assembler,
                c"Float32Array".as_ptr(),
            )),
        );
        rt::object!(
            return_float64array = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeStubAssembler::bind(&raw mut (*this).base.base, return_float64array);
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_string(CodeAssembler::string_constant(
                &raw mut (*this).base.base.base_code_assembler,
                c"Float64Array".as_ptr(),
            )),
        );
        rt::object!(
            return_float16array = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeStubAssembler::bind(&raw mut (*this).base.base, return_float16array);
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_string(CodeAssembler::string_constant(
                &raw mut (*this).base.base.base_code_assembler,
                c"Float16Array".as_ptr(),
            )),
        );
        // clang-format off
        // The TYPED_ARRAYS macro is invoked twice because while the RAB/GSAB-backed
        // TAs have distinct ElementsKinds internally, they have the same "class"
        // name for toString output.
        let mut elements_kind_labels: [*mut CodeAssemblerLabel; 24] = [
            return_uint8array,
            return_int8array,
            return_uint16array,
            return_int16array,
            return_uint32array,
            return_int32array,
            return_biguint64array,
            return_bigint64array,
            return_uint8_clampedarray,
            return_float32array,
            return_float64array,
            return_float16array,
            return_uint8array,
            return_int8array,
            return_uint16array,
            return_int16array,
            return_uint32array,
            return_int32array,
            return_biguint64array,
            return_bigint64array,
            return_uint8_clampedarray,
            return_float32array,
            return_float64array,
            return_float16array,
        ];
        // The use of FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND below is not a typo! This
        // computes an index into elements_kind_labels, and all TypedArray
        // ElementsKind values are contiguous.
        let mut elements_kinds: [i32; 24] = [
            ElementsKind::UINT8_ELEMENTS as i32 - ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32,
            ElementsKind::INT8_ELEMENTS as i32 - ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32,
            ElementsKind::UINT16_ELEMENTS as i32 - ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32,
            ElementsKind::INT16_ELEMENTS as i32 - ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32,
            ElementsKind::UINT32_ELEMENTS as i32 - ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32,
            ElementsKind::INT32_ELEMENTS as i32 - ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32,
            ElementsKind::BIGUINT64_ELEMENTS as i32 - ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32,
            ElementsKind::BIGINT64_ELEMENTS as i32 - ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32,
            ElementsKind::UINT8_CLAMPED_ELEMENTS as i32 - ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32,
            ElementsKind::FLOAT32_ELEMENTS as i32 - ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32,
            ElementsKind::FLOAT64_ELEMENTS as i32 - ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32,
            ElementsKind::FLOAT16_ELEMENTS as i32 - ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32,
            ElementsKind::RAB_GSAB_UINT8_ELEMENTS as i32 - ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32,
            ElementsKind::RAB_GSAB_INT8_ELEMENTS as i32 - ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32,
            ElementsKind::RAB_GSAB_UINT16_ELEMENTS as i32 - ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32,
            ElementsKind::RAB_GSAB_INT16_ELEMENTS as i32 - ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32,
            ElementsKind::RAB_GSAB_UINT32_ELEMENTS as i32 - ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32,
            ElementsKind::RAB_GSAB_INT32_ELEMENTS as i32 - ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32,
            ElementsKind::RAB_GSAB_BIGUINT64_ELEMENTS as i32
                - ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32,
            ElementsKind::RAB_GSAB_BIGINT64_ELEMENTS as i32
                - ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32,
            ElementsKind::RAB_GSAB_UINT8_CLAMPED_ELEMENTS as i32
                - ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32,
            ElementsKind::RAB_GSAB_FLOAT32_ELEMENTS as i32 - ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32,
            ElementsKind::RAB_GSAB_FLOAT64_ELEMENTS as i32 - ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32,
            ElementsKind::RAB_GSAB_FLOAT16_ELEMENTS as i32 - ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32,
        ];
        // clang-format on

        // We offset the dispatch by FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND, so that
        // this can be turned into a non-sparse table switch for ideal performance.
        bind_2!(this, if_receiverisheapobject);
        let receiver_heap_object = cast_4!(this, receiver);
        let elements_kind = CodeAssembler::int32_sub(
            &raw mut (*this).base.base.base_code_assembler,
            CodeStubAssembler::load_elements_kind(&raw mut (*this).base.base, receiver_heap_object),
            CodeAssembler::int32_constant(
                &raw mut (*this).base.base.base_code_assembler,
                ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32,
            ),
        );
        CodeAssembler::switch_i32(
            &raw mut (*this).base.base.base_code_assembler,
            elements_kind.to_node_ptr(),
            return_undefined,
            &raw mut elements_kinds as *const i32,
            &raw mut elements_kind_labels as *mut *mut CodeAssemblerLabel,
            typed_elements_kind_count,
        );
        bind_2!(this, return_undefined);
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
                &raw mut (*this).base.base,
            )),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TypedArrayBuiltinsAssembler::destroy(this as *mut TypedArrayBuiltinsAssembler);
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_128,
        loc: SourceLocation,
    ) -> TNode<Object> {
        // https://tc39.es/ecma262/#sec-get-%typedarray%.prototype-@@tostringtag
        CodeAssembler::parameter_object(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        TypedArrayBuiltinsAssembler::construct(this as *mut TypedArrayBuiltinsAssembler, state);
        // https://tc39.es/ecma262/#sec-get-%typedarray%.prototype-@@tostringtag
    }
}

impl rt::Destroy for TypedArrayPrototypeToStringTagAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut TypedArrayPrototypeToStringTagAssembler) {
        TypedArrayPrototypeToStringTagAssembler::destroy(this)
    }
}
