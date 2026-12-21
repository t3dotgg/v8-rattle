// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-typed-array-gen.cc, src/builtins/builtins-typed-array-gen.h

use crate::builtin_definitions::builtin;
use crate::gen_::torque_generated::csa_types::TorqueStructTypedArrayElementsInfo;
use crate::include::v8_internal::HEAP_OBJECT_TAG;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::functional::function_7;
use crate::lib::optional::{NULLOPT, optional_3};
use crate::lib::source_location::source_location;
use crate::lib::utility::make_pair;
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_1};
use crate::src::base::flags::Flags;
use crate::src::base::logging::unreachable;
use crate::src::base::macros::arraysize;
use crate::src::builtins::builtins::Generate;
use crate::src::builtins::builtins_descriptors::{
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_121,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_122,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_123,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_127,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_128,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_33,
};
use crate::src::builtins::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_1130_VALUE, SOURCE_LOCATION_IMPL_1332_VALUE, SOURCE_LOCATION_IMPL_1450_VALUE,
    SOURCE_LOCATION_IMPL_160_VALUE, SOURCE_LOCATION_IMPL_1616_VALUE, SOURCE_LOCATION_IMPL_1733_VALUE,
    SOURCE_LOCATION_IMPL_1779_VALUE, SOURCE_LOCATION_IMPL_2009_VALUE, SOURCE_LOCATION_IMPL_430_VALUE,
    SOURCE_LOCATION_IMPL_737_VALUE, SOURCE_LOCATION_IMPL_839_VALUE, SOURCE_LOCATION_IMPL_903_VALUE,
};
use crate::src::builtins::copies::src::codegen::tnode::{
    MACHINE_REPRESENTATION_OF_VALUE, PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T, PHI_MACHINE_REPRESENTATION_OF_MAP,
};
use crate::src::codegen::code_stub_assembler::{
    AllocationFlag, CodeStubArguments, CodeStubAssembler, StoreElementTypedArray,
};
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::tnode::{
    BoolT, ExternalPointerHandleT, Float16RawBitsT, Float32T, Float64T, Int32T, IntPtrT,
    MACHINE_REPRESENTATION_OF_VALUE_2, MachineRepresentationOf, PHI_MACHINE_REPRESENTATION_OF_UINT_PTR_T, RawPtrT,
    TNode, UintPtrT, Word32T,
};
use crate::src::common::globals::{BranchHint, GotoHint, TAGGED_SIZE, TypedArrayAccessMode};
use crate::src::common::message_template::MessageTemplate;
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerLabel, CodeAssemblerLabelType, CodeAssemblerState, TypedCodeAssemblerVariable, cast,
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
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::union::{JSAny, Numeric};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::runtime::runtime::FunctionId;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::common::globals::PtrComprCageBase};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedArrayBuiltinsAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(TypedArrayBuiltinsAssembler, base: CodeStubAssembler);

impl TypedArrayBuiltinsAssembler {
    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn is_track_array_buffer_views_enabled(&self) -> TNode<BoolT> {
        self.load_runtime_flag(ExternalReference::address_of_track_array_buffer_views_flag())
    }
}

impl rt::Destroy for TypedArrayBuiltinsAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut TypedArrayBuiltinsAssembler) { TypedArrayBuiltinsAssembler::destroy(&*this) }
}

impl TypedArrayBuiltinsAssembler {
    // -----------------------------------------------------------------------------
    // ES6 section 22.2 TypedArray Objects

    /// Sets the embedder fields to 0 for a TypedArray which is under construction.
    pub unsafe fn setup_typed_array_embedder_fields(&self, holder: TNode<JSTypedArray>) {
        self.initialize_jsapi_object_with_embedder_slots_cpp_heap_wrapper_ptr(TNode::from_t_node_js_typed_array(
            holder,
        ));
        let mut offset = JSTypedArray::HEADER_SIZE;
        while offset < JSTypedArray::SIZE_WITH_EMBEDDER_FIELDS {
            // TODO(v8:10391, saelo): Handle external pointers in EmbedderDataSlot
            self.store_object_field(TNode::from_t_node_js_typed_array(holder), offset, self.smi_constant_i32(0));
            offset += TAGGED_SIZE;
        }
    }

    /// Allocate a new ArrayBuffer and initialize it with empty properties and
    /// elements.
    /// TODO(bmeurer,v8:4153): Rename this and maybe fix up the implementation a bit.
    pub unsafe fn allocate_empty_on_heap_buffer(&self, context: TNode<Context>) -> TNode<JSArrayBuffer> {
        let native_context = self.load_native_context(context);
        let map = cast!(
            self,
            self.base_torque_generated_exported_macros_assembler.LoadContextElementNoCell_3(
                TNode::from_t_node_native_context(native_context),
                ContextField::ARRAY_BUFFER_MAP_INDEX as i32
            ),
            Object,
            Map
        );
        let empty_fixed_array = TNode::from_t_node_read_only(self.empty_fixed_array_constant());
        let buffer = self.unchecked_cast_t_node::<JSArrayBuffer, HeapObject>(self.allocate_i32(
            JSArrayBuffer::SIZE_WITH_EMBEDDER_FIELDS,
            <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
        ));
        self.store_map_no_write_barrier_map(TNode::from_t_node_js_array_buffer(buffer), map);
        self.store_object_field_no_write_barrier_i32::<FixedArray, { MACHINE_REPRESENTATION_OF_VALUE_2 as u8 }>(
            TNode::from_t_node_js_array_buffer(buffer),
            offset_of!(JSArray, base.base.properties_or_hash) as i32,
            empty_fixed_array,
        );
        self.store_object_field_no_write_barrier_i32::<FixedArray, { MACHINE_REPRESENTATION_OF_VALUE_2 as u8 }>(
            TNode::from_t_node_js_array_buffer(buffer),
            offset_of!(JSObject, elements) as i32,
            empty_fixed_array,
        );
        let bitfield_value: i32 = (1 << BIT_FIELD_SHIFT_0) | (1 << BIT_FIELD_SHIFT_1);
        self.store_object_field_no_write_barrier_i32::<Int32T, { MACHINE_REPRESENTATION_OF_VALUE as u8 }>(
            TNode::from_t_node_js_array_buffer(buffer),
            offset_of!(JSArrayBuffer, bit_field) as i32,
            self.int32_constant(bitfield_value),
        );
        self.store_object_field_no_write_barrier_i32::<Smi, { MachineRepresentationOf::<Smi>::VALUE as u8 }>(
            TNode::from_t_node_js_array_buffer(buffer),
            offset_of!(JSArrayBuffer, views_or_detach_key) as i32,
            self.smi_constant_i32(JSArrayBuffer::NO_VIEW.value()),
        );
        self.store_bounded_size_to_object(
            TNode::from_t_node_js_array_buffer(buffer),
            offset_of!(JSArrayBuffer, raw_byte_length) as i32,
            self.uint_ptr_constant(0),
        );
        self.store_bounded_size_to_object(
            TNode::from_t_node_js_array_buffer(buffer),
            offset_of!(JSArrayBuffer, raw_max_byte_length) as i32,
            self.uint_ptr_constant(0),
        );
        self.store_sandboxed_pointer_to_object(
            TNode::from_t_node_js_array_buffer(buffer),
            offset_of!(JSArrayBuffer, backing_store) as i32,
            self.empty_backing_store_buffer_constant(),
        );
        // When pointer compression is enabled, the extension slot contains a
        // (lazily-initialized) external pointer handle.
        self.store_object_field_no_write_barrier_i32::<ExternalPointerHandleT, { MACHINE_REPRESENTATION_OF_VALUE as u8 }>(TNode::from_t_node_js_array_buffer(buffer), offset_of!(JSArrayBuffer, extension) as i32, self.external_pointer_handle_null_constant());
        self.initialize_jsapi_object_with_embedder_slots_cpp_heap_wrapper_ptr(TNode::from_t_node_js_array_buffer(
            buffer,
        ));
        let mut offset = JSArrayBuffer::HEADER_SIZE;
        while offset < JSArrayBuffer::SIZE_WITH_EMBEDDER_FIELDS {
            // TODO(v8:10391, saelo): Handle external pointers in EmbedderDataSlot
            self.store_object_field_no_write_barrier_i32::<Smi, { MachineRepresentationOf::<Smi>::VALUE as u8 }>(
                TNode::from_t_node_js_array_buffer(buffer),
                offset,
                self.smi_constant_i32(0),
            );
            offset += TAGGED_SIZE;
        }
        buffer
    }
}

impl Generate {
    pub unsafe fn TypedArrayBaseConstructor(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = TypedArrayBaseConstructorAssembler::construct(state));
        state.set_initial_debug_information(
            c"TypedArrayBaseConstructor".p(),
            c"../../src/builtins/builtins-typed-array-gen.cc".p(),
            99,
        );
        assembler.emit_builtin_prolog(builtin::TypedArrayBaseConstructor);
        assembler.generate_typed_array_base_constructor_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedArrayBaseConstructorAssembler {
    pub base: TypedArrayBuiltinsAssembler,
}

rt::derives!(TypedArrayBaseConstructorAssembler, base: TypedArrayBuiltinsAssembler);

impl TypedArrayBaseConstructorAssembler {
    pub unsafe fn generate_typed_array_base_constructor_impl(&self) {
        let context = self.parameter(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_127::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1332_VALUE.p() }),
        );
        self.throw_type_error(context, MessageTemplate::ConstructAbstractClass, c"TypedArray".p(), Ptr::null());
    }

    #[inline]
    pub unsafe fn destroy(&self) { TypedArrayBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_127,
        loc: SourceLocation,
    ) -> TNode<Context> {
        CodeAssembler::parameter::<Context>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        TypedArrayBuiltinsAssembler::construct(self, state);
    }
}

impl rt::Destroy for TypedArrayBaseConstructorAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut TypedArrayBaseConstructorAssembler) {
        TypedArrayBaseConstructorAssembler::destroy(&*this)
    }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-typedarray-constructors
    pub unsafe fn TypedArrayConstructor(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // https://tc39.es/ecma262/#sec-typedarray-constructors
        rt::object!(assembler = TypedArrayConstructorAssembler::construct(state));
        state.set_initial_debug_information(
            c"TypedArrayConstructor".p(),
            c"../../src/builtins/builtins-typed-array-gen.cc".p(),
            106,
        );
        assembler.emit_builtin_prolog(builtin::TypedArrayConstructor);
        assembler.generate_typed_array_constructor_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedArrayConstructorAssembler {
    pub base: TypedArrayBuiltinsAssembler,
}

rt::derives!(TypedArrayConstructorAssembler, base: TypedArrayBuiltinsAssembler);

impl TypedArrayConstructorAssembler {
    pub unsafe fn generate_typed_array_constructor_impl(&self) {
        let context = self.parameter::<Context>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_33::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_903_VALUE.p() }),
        );
        let target = self.parameter::<JSFunction>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_33::JSTarget,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1616_VALUE.p() }),
        );
        let new_target = self.parameter::<Object>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_33::JSNewTarget,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1450_VALUE.p() }),
        );
        let argc =
            self.change_int32_to_int_ptr(TNode::from_t_node_int32_t(self.unchecked_parameter(
                BuiltinArrayIncludesInterfaceDescriptorParameterIndices_33::JSActualArgumentsCount,
            )));
        rt::local!(args = CodeStubArguments::construct(self.base.base.p(), argc));
        let arg1 = TNode::<Object>::from_t_node_js_any(args.get_optional_argument_value_i32(0));
        let arg2 = TNode::<Object>::from_t_node_js_any(args.get_optional_argument_value_i32(1));
        let arg3 = TNode::<Object>::from_t_node_js_any(args.get_optional_argument_value_i32(2));
        // If new_target is undefined, throw a type_error exception.
        // All the TypedArray constructors have this as the first step:
        // https://tc39.es/ecma262/#sec-typedarray-constructors
        rt::object!(
            throwtypeerror =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        self.goto_if(
            TNode::from_t_node(self.is_undefined(
                new_target,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_430_VALUE.p() }),
            )),
            throwtypeerror,
            GotoHint::None,
        );
        let result = self.call_builtin_with_5_args::<JSAny, JSFunction, Object, Object, Object, Object>(
            builtin::CreateTypedArray,
            TNode::from_t_node_context(context),
            target,
            new_target,
            arg1,
            arg2,
            arg3,
        );
        args.pop_and_return(result);
        self.bind(throwtypeerror);
        let name = cast!(
            self,
            self.call_runtime_with_arg_2::<Object, JSFunction>(
                FunctionId::GetFunctionName,
                TNode::from_t_node_context(context),
                target
            ),
            Object,
            String
        );
        self.throw_type_error_object(
            context,
            MessageTemplate::ConstructorNotFunction,
            optional_3::from_value_3::<_, String>(name),
            optional_3::from_nullopt_t(NULLOPT),
            optional_3::from_nullopt_t(NULLOPT),
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { TypedArrayBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_33,
        loc: SourceLocation,
    ) -> TNode<T> {
        // https://tc39.es/ecma262/#sec-typedarray-constructors
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        TypedArrayBuiltinsAssembler::construct(self, state);
        // https://tc39.es/ecma262/#sec-typedarray-constructors
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_33,
    ) -> TNode<Int32T> {
        // https://tc39.es/ecma262/#sec-typedarray-constructors
        CodeAssembler::unchecked_parameter::<Int32T>(self, index as i32)
    }
}

impl rt::Destroy for TypedArrayConstructorAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut TypedArrayConstructorAssembler) { TypedArrayConstructorAssembler::destroy(&*this) }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-get-%typedarray%.prototype.bytelength
    pub unsafe fn TypedArrayPrototypeByteLength(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // https://tc39.es/ecma262/#sec-get-%typedarray%.prototype.bytelength
        rt::object!(assembler = TypedArrayPrototypeByteLengthAssembler::construct(state));
        state.set_initial_debug_information(
            c"TypedArrayPrototypeByteLength".p(),
            c"../../src/builtins/builtins-typed-array-gen.cc".p(),
            137,
        );
        assembler.emit_builtin_prolog(builtin::TypedArrayPrototypeByteLength);
        assembler.generate_typed_array_prototype_byte_length_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedArrayPrototypeByteLengthAssembler {
    pub base: TypedArrayBuiltinsAssembler,
}

rt::derives!(TypedArrayPrototypeByteLengthAssembler, base: TypedArrayBuiltinsAssembler);

impl TypedArrayPrototypeByteLengthAssembler {
    pub unsafe fn generate_typed_array_prototype_byte_length_impl(&self) {
        let method_name = c"get TypedArray.prototype.byteLength".p();
        let context = self.parameter::<Context>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_121::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2009_VALUE.p() }),
        );
        let receiver = self.parameter::<Object>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_121::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_160_VALUE.p() }),
        );
        rt::object!(
            variable_length =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            normal = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            zero = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        // Check if the {receiver} is actually a JSTypedArray.
        self.throw_if_not_js_typed_array(context, receiver, zero, method_name);
        let receiver_array = cast!(self, receiver, Object, JSTypedArray);
        let receiver_buffer = self.load_js_array_buffer_view_buffer(TNode::from_t_node_js_typed_array(receiver_array));
        self.branch_integral_t(
            TNode::from_t_node(
                self.base_torque_generated_exported_macros_assembler
                    .IsVariableLengthJSArrayBufferView(TNode::from_t_node_js_typed_array(receiver_array)),
            ),
            variable_length,
            normal,
            BranchHint::None,
        );
        self.bind(variable_length);
        self.return_(TNode::from_t_node_number(self.change_uint_ptr_to_tagged(
            self.load_variable_length_js_typed_array_byte_length(context, receiver_array, receiver_buffer),
        )));
        self.bind(normal);
        self.goto_if(
            TNode::from_t_node(self.base_torque_generated_exported_macros_assembler.IsDetachedBuffer(receiver_buffer)),
            zero,
            GotoHint::None,
        );
        self.return_(TNode::from_t_node_number(self.change_uint_ptr_to_tagged(
            self.load_js_array_buffer_view_byte_length(TNode::from_t_node_js_typed_array(receiver_array)),
        )));
        self.bind(zero);
        self.return_(TNode::from_t_node_smi(self.smi_constant_i32(0)));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TypedArrayBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_121,
        loc: SourceLocation,
    ) -> TNode<T> {
        // https://tc39.es/ecma262/#sec-get-%typedarray%.prototype.bytelength
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        TypedArrayBuiltinsAssembler::construct(self, state);
        // https://tc39.es/ecma262/#sec-get-%typedarray%.prototype.bytelength
    }
}

impl rt::Destroy for TypedArrayPrototypeByteLengthAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut TypedArrayPrototypeByteLengthAssembler) {
        TypedArrayPrototypeByteLengthAssembler::destroy(&*this)
    }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-get-%typedarray%.prototype.byteoffset
    pub unsafe fn TypedArrayPrototypeByteOffset(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // https://tc39.es/ecma262/#sec-get-%typedarray%.prototype.byteoffset
        rt::object!(assembler = TypedArrayPrototypeByteOffsetAssembler::construct(state));
        state.set_initial_debug_information(
            c"TypedArrayPrototypeByteOffset".p(),
            c"../../src/builtins/builtins-typed-array-gen.cc".p(),
            171,
        );
        assembler.emit_builtin_prolog(builtin::TypedArrayPrototypeByteOffset);
        assembler.generate_typed_array_prototype_byte_offset_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedArrayPrototypeByteOffsetAssembler {
    pub base: TypedArrayBuiltinsAssembler,
}

rt::derives!(TypedArrayPrototypeByteOffsetAssembler, base: TypedArrayBuiltinsAssembler);

impl TypedArrayPrototypeByteOffsetAssembler {
    pub unsafe fn generate_typed_array_prototype_byte_offset_impl(&self) {
        let method_name = c"get TypedArray.prototype.byteOffset".p();
        let context = self.parameter::<Context>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_122::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_839_VALUE.p() }),
        );
        let receiver = self.parameter::<Object>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_122::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1130_VALUE.p() }),
        );
        rt::object!(
            detached_or_oob =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            not_detached_nor_oob =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        // Check if the {receiver} is actually a JSTypedArray.
        self.throw_if_not_js_typed_array(context, receiver, detached_or_oob, method_name);
        // Default to zero if the {receiver}s buffer was detached / out of bounds.
        self.is_js_array_buffer_view_detached_or_out_of_bounds(
            cast!(self, receiver, Object, JSArrayBufferView),
            detached_or_oob,
            not_detached_nor_oob,
        );
        self.bind(detached_or_oob);
        self.return_(TNode::from_t_node_number(self.change_uint_ptr_to_tagged(self.uint_ptr_constant(0))));
        self.bind(not_detached_nor_oob);
        self.return_(TNode::from_t_node_number(self.change_uint_ptr_to_tagged(
            self.load_js_array_buffer_view_byte_offset(cast!(self, receiver, Object, JSArrayBufferView)),
        )));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TypedArrayBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_122,
        loc: SourceLocation,
    ) -> TNode<T> {
        // https://tc39.es/ecma262/#sec-get-%typedarray%.prototype.byteoffset
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        TypedArrayBuiltinsAssembler::construct(self, state);
        // https://tc39.es/ecma262/#sec-get-%typedarray%.prototype.byteoffset
    }
}

impl rt::Destroy for TypedArrayPrototypeByteOffsetAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut TypedArrayPrototypeByteOffsetAssembler) {
        TypedArrayPrototypeByteOffsetAssembler::destroy(&*this)
    }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-get-%typedarray%.prototype.length
    pub unsafe fn TypedArrayPrototypeLength(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // https://tc39.es/ecma262/#sec-get-%typedarray%.prototype.length
        rt::object!(assembler = TypedArrayPrototypeLengthAssembler::construct(state));
        state.set_initial_debug_information(
            c"TypedArrayPrototypeLength".p(),
            c"../../src/builtins/builtins-typed-array-gen.cc".p(),
            193,
        );
        assembler.emit_builtin_prolog(builtin::TypedArrayPrototypeLength);
        assembler.generate_typed_array_prototype_length_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedArrayPrototypeLengthAssembler {
    pub base: TypedArrayBuiltinsAssembler,
}

rt::derives!(TypedArrayPrototypeLengthAssembler, base: TypedArrayBuiltinsAssembler);

impl TypedArrayPrototypeLengthAssembler {
    pub unsafe fn generate_typed_array_prototype_length_impl(&self) {
        let method_name = c"get TypedArray.prototype.length".p();
        let context = self.parameter::<Context>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_123::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1779_VALUE.p() }),
        );
        let receiver = self.parameter::<Object>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_123::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1733_VALUE.p() }),
        );
        rt::object!(
            detached = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            end = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        // Check if the {receiver} is actually a JSTypedArray.
        self.throw_if_not_js_typed_array(context, receiver, detached, method_name);
        let receiver_array = cast!(self, receiver, Object, JSTypedArray);
        rt::object!(
            TypedCodeAssemblerVariable<UintPtrT>,
            length = TypedCodeAssemblerVariable::<UintPtrT>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_UINT_PTR_T as u8 },
            >(self.base_code_assembler.p())
        );
        length.assign(self.load_js_typed_array_length_and_validate(
            receiver_array,
            TypedArrayAccessMode::Read,
            detached,
            optional_3::from_nullopt_t(NULLOPT),
        ));
        self.return_(TNode::from_t_node_number(self.change_uint_ptr_to_tagged(length.value())));
        self.bind(detached);
        self.return_(TNode::from_t_node_number(self.change_uint_ptr_to_tagged(self.uint_ptr_constant(0))));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TypedArrayBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_123,
        loc: SourceLocation,
    ) -> TNode<T> {
        // https://tc39.es/ecma262/#sec-get-%typedarray%.prototype.length
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        TypedArrayBuiltinsAssembler::construct(self, state);
        // https://tc39.es/ecma262/#sec-get-%typedarray%.prototype.length
    }
}

impl rt::Destroy for TypedArrayPrototypeLengthAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut TypedArrayPrototypeLengthAssembler) {
        TypedArrayPrototypeLengthAssembler::destroy(&*this)
    }
}

impl TypedArrayBuiltinsAssembler {
    /// Returns true if kind is either UINT8_ELEMENTS, UINT8_CLAMPED_ELEMENTS,
    /// RAB_GSAB_UINT8_ELEMENTS, or RAB_GSAB_UINT8_CLAMPED_ELEMENTS.
    pub unsafe fn is_uint8_elements_kind(&self, kind: TNode<Int32T>) -> TNode<BoolT> {
        self.word32_or_bool_t(
            self.word32_or_bool_t(
                self.word32_equal_word32_t(
                    TNode::from_t_node_int32_t(kind),
                    TNode::from_t_node_int32_t(self.int32_constant(ElementsKind::UINT8_ELEMENTS as i32)),
                ),
                self.word32_equal_word32_t(
                    TNode::from_t_node_int32_t(kind),
                    TNode::from_t_node_int32_t(self.int32_constant(ElementsKind::UINT8_CLAMPED_ELEMENTS as i32)),
                ),
            ),
            self.word32_or_bool_t(
                self.word32_equal_word32_t(
                    TNode::from_t_node_int32_t(kind),
                    TNode::from_t_node_int32_t(self.int32_constant(ElementsKind::RAB_GSAB_UINT8_ELEMENTS as i32)),
                ),
                self.word32_equal_word32_t(
                    TNode::from_t_node_int32_t(kind),
                    TNode::from_t_node_int32_t(
                        self.int32_constant(ElementsKind::RAB_GSAB_UINT8_CLAMPED_ELEMENTS as i32),
                    ),
                ),
            ),
        )
    }

    /// Returns true if kind is either BIGINT64_ELEMENTS, BIGUINT64_ELEMENTS,
    /// RAB_GSAB_BIGINT64_ELEMENTS, or RAB_GSAB_BIGUINT64_ELEMENTS.
    pub unsafe fn is_bigint64_elements_kind(&self, kind: TNode<Int32T>) -> TNode<BoolT> {
        const { assert!(ElementsKind::BIGUINT64_ELEMENTS as i32 + 1 == ElementsKind::BIGINT64_ELEMENTS as i32) };
        self.word32_or_bool_t(
            self.is_elements_kind_in_range(kind, ElementsKind::BIGUINT64_ELEMENTS, ElementsKind::BIGINT64_ELEMENTS),
            self.is_elements_kind_in_range(
                kind,
                ElementsKind::RAB_GSAB_BIGUINT64_ELEMENTS,
                ElementsKind::RAB_GSAB_BIGINT64_ELEMENTS,
            ),
        )
    }

    /// Returns the byte size of an element for a TypedArray elements kind.
    pub unsafe fn get_typed_array_element_size(&self, elements_kind: TNode<Int32T>) -> TNode<IntPtrT> {
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            element_size = TypedCodeAssemblerVariable::<IntPtrT>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(self.base_code_assembler.p())
        );
        self.dispatch_typed_array_by_elements_kind(
            TNode::from_t_node_int32_t(elements_kind),
            Ptr::to(
                &mut rt::scoped::<function_7<u8, i32>>(rt::function!(
                    move |el_kind: ElementsKind, size: i32, typed_array_fun_index: i32| {
                        element_size.assign(self.int_ptr_constant(size as isize));
                    }
                ))
                .0,
            ),
        );
        element_size.value()
    }

    /// Returns information (byte size and map) about a TypedArray's elements.
    pub unsafe fn get_typed_array_elements_info(
        &self,
        typed_array: TNode<JSTypedArray>,
    ) -> TorqueStructTypedArrayElementsInfo {
        self.get_typed_array_elements_info_map(self.load_map(TNode::from_t_node_js_typed_array(typed_array)))
    }

    pub unsafe fn get_typed_array_elements_info_map(&self, map: TNode<Map>) -> TorqueStructTypedArrayElementsInfo {
        let elements_kind = self.load_map_elements_kind(map);
        rt::object!(
            TypedCodeAssemblerVariable<UintPtrT>,
            var_size_log2 = TypedCodeAssemblerVariable::<UintPtrT>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_UINT_PTR_T as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            TypedCodeAssemblerVariable<Map>,
            var_map = TypedCodeAssemblerVariable::<Map>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_MAP as u8 }>(
                self.base_code_assembler.p()
            )
        );
        ReadOnlyRoots::from_isolate(self.isolate());
        self.dispatch_typed_array_by_elements_kind(
            TNode::from_t_node_int32_t(elements_kind),
            Ptr::to(
                &mut rt::scoped::<function_7<u8, i32>>(rt::function!(
                    move |kind: ElementsKind, size: i32, typed_array_fun_index: i32| {
                        rt::dcheck!(size > 0);
                        var_size_log2.assign(self.uint_ptr_constant(elements_kind_to_shift_size(kind) as usize));
                    }
                ))
                .0,
            ),
        );
        TorqueStructTypedArrayElementsInfo { size_log2: var_size_log2.value(), kind: elements_kind }
    }

    pub unsafe fn get_default_constructor(
        &self,
        context: TNode<Context>,
        exemplar: TNode<JSTypedArray>,
    ) -> TNode<JSFunction> {
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            context_slot = TypedCodeAssemblerVariable::<IntPtrT>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(self.base_code_assembler.p())
        );
        let elements_kind = self.load_elements_kind(TNode::from_t_node_js_typed_array(exemplar));
        self.dispatch_typed_array_by_elements_kind(
            TNode::from_t_node_int32_t(elements_kind),
            Ptr::to(
                &mut rt::scoped::<function_7<u8, i32>>(rt::function!(
                    move |el_kind: ElementsKind, size: i32, typed_array_function_index: i32| {
                        context_slot.assign(self.int_ptr_constant(typed_array_function_index as isize));
                    }
                ))
                .0,
            ),
        );
        cast!(
            self,
            self.base_torque_generated_exported_macros_assembler.LoadContextElementNoCell(
                TNode::from_t_node_native_context(self.load_native_context(context)),
                context_slot.value()
            ),
            Object,
            JSFunction
        )
    }

    /// Implements `ValidateTypedArray` except the
    /// `IsTypedArrayOutOfBounds(taRecord)` check. Useful if later code already
    /// does that validation. https://tc39.es/ecma262/#sec-validatetypedarray
    pub unsafe fn partially_validate_typed_array_maybe_oob(
        &self,
        context: TNode<Context>,
        obj: TNode<Object>,
        method_name: Ptr<i8>,
        access_mode: TypedArrayAccessMode,
    ) -> TNode<JSTypedArray> {
        rt::object!(
            success = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            fail = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        // If it is not a typed array, throw
        self.throw_if_not_js_typed_array(context, obj, fail, method_name);
        // If the typed array's buffer is detached or immutable, throw
        let buffer = self.load_js_array_buffer_view_buffer(cast!(self, obj, Object, JSArrayBufferView));
        self.goto_if(
            TNode::from_t_node(self.base_torque_generated_exported_macros_assembler.IsDetachedBuffer(buffer)),
            fail,
            GotoHint::None,
        );
        if matches!(access_mode, TypedArrayAccessMode::Write) {
            self.goto_if(
                TNode::from_t_node(self.base_torque_generated_exported_macros_assembler.IsImmutableArrayBuffer(buffer)),
                fail,
                GotoHint::None,
            );
        }
        self.goto(success);
        self.bind(fail);
        if matches!(access_mode, TypedArrayAccessMode::Write) {
            self.throw_type_error(
                context,
                MessageTemplate::TypedArrayValidateWriteErrorOperation,
                method_name,
                Ptr::null(),
            );
        } else {
            self.throw_type_error(context, MessageTemplate::TypedArrayValidateErrorOperation, method_name, Ptr::null());
        }
        self.bind(success);
        // Does not check for OOB since the clients of this function do that already.

        cast!(self, obj, Object, JSTypedArray)
    }

    /// Implements `ValidateTypedArray` and also returns the length.
    /// https://tc39.es/ecma262/#sec-validatetypedarray
    pub unsafe fn validate_typed_array_and_get_length(
        &self,
        context: TNode<Context>,
        obj: TNode<Object>,
        method_name: Ptr<i8>,
        access_mode: TypedArrayAccessMode,
    ) -> TNode<UintPtrT> {
        rt::object!(
            success = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            fail = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        // If it is not a typed array, throw
        self.throw_if_not_js_typed_array(context, obj, fail, method_name);
        let length = self.load_js_typed_array_length_and_validate(
            cast!(self, obj, Object, JSTypedArray),
            access_mode,
            fail,
            optional_3::from_nullopt_t(NULLOPT),
        );
        self.goto(success);
        self.bind(fail);
        if matches!(access_mode, TypedArrayAccessMode::Write) {
            self.throw_type_error(
                context,
                MessageTemplate::TypedArrayValidateWriteErrorOperation,
                method_name,
                Ptr::null(),
            );
        } else {
            self.throw_type_error(context, MessageTemplate::TypedArrayValidateErrorOperation, method_name, Ptr::null());
        }
        self.bind(success);
        length
    }

    pub unsafe fn call_c_memmove(
        &self,
        dest_ptr: TNode<RawPtrT>,
        src_ptr: TNode<RawPtrT>,
        byte_length: TNode<UintPtrT>,
    ) {
        let memmove = self.external_constant(ExternalReference::libc_memmove_function());
        self.call_c_function_with_3_cargs::<RawPtrT, RawPtrT, UintPtrT>(
            memmove.to_node_ptr(),
            optional_3::from_value(MachineType::AnyTagged()),
            make_pair::<MachineType, Ptr<TNode<RawPtrT>>, _, _, MachineType, TNode<RawPtrT>>(
                MachineType::Pointer(),
                dest_ptr,
            ),
            make_pair::<MachineType, Ptr<TNode<RawPtrT>>, _, _, MachineType, TNode<RawPtrT>>(
                MachineType::Pointer(),
                src_ptr,
            ),
            make_pair::<MachineType, Ptr<TNode<UintPtrT>>, _, _, MachineType, TNode<UintPtrT>>(
                MachineType::UintPtr(),
                byte_length,
            ),
        );
    }

    pub unsafe fn call_c_relaxed_memmove(
        &self,
        dest_ptr: TNode<RawPtrT>,
        src_ptr: TNode<RawPtrT>,
        byte_length: TNode<UintPtrT>,
    ) {
        let memmove = self.external_constant(ExternalReference::relaxed_memmove_function());
        self.call_c_function_with_3_cargs::<RawPtrT, RawPtrT, UintPtrT>(
            memmove.to_node_ptr(),
            optional_3::from_value(MachineType::AnyTagged()),
            make_pair::<MachineType, Ptr<TNode<RawPtrT>>, _, _, MachineType, TNode<RawPtrT>>(
                MachineType::Pointer(),
                dest_ptr,
            ),
            make_pair::<MachineType, Ptr<TNode<RawPtrT>>, _, _, MachineType, TNode<RawPtrT>>(
                MachineType::Pointer(),
                src_ptr,
            ),
            make_pair::<MachineType, Ptr<TNode<UintPtrT>>, _, _, MachineType, TNode<UintPtrT>>(
                MachineType::UintPtr(),
                byte_length,
            ),
        );
    }

    pub unsafe fn call_c_memcpy(
        &self,
        dest_ptr: TNode<RawPtrT>,
        src_ptr: TNode<RawPtrT>,
        byte_length: TNode<UintPtrT>,
    ) {
        let memcpy = self.external_constant(ExternalReference::libc_memcpy_function());
        self.call_c_function_with_3_cargs::<RawPtrT, RawPtrT, UintPtrT>(
            memcpy.to_node_ptr(),
            optional_3::from_value(MachineType::AnyTagged()),
            make_pair::<MachineType, Ptr<TNode<RawPtrT>>, _, _, MachineType, TNode<RawPtrT>>(
                MachineType::Pointer(),
                dest_ptr,
            ),
            make_pair::<MachineType, Ptr<TNode<RawPtrT>>, _, _, MachineType, TNode<RawPtrT>>(
                MachineType::Pointer(),
                src_ptr,
            ),
            make_pair::<MachineType, Ptr<TNode<UintPtrT>>, _, _, MachineType, TNode<UintPtrT>>(
                MachineType::UintPtr(),
                byte_length,
            ),
        );
    }

    pub unsafe fn call_c_relaxed_memcpy(
        &self,
        dest_ptr: TNode<RawPtrT>,
        src_ptr: TNode<RawPtrT>,
        byte_length: TNode<UintPtrT>,
    ) {
        let relaxed_memcpy = self.external_constant(ExternalReference::relaxed_memcpy_function());
        self.call_c_function_with_3_cargs::<RawPtrT, RawPtrT, UintPtrT>(
            relaxed_memcpy.to_node_ptr(),
            optional_3::from_value(MachineType::AnyTagged()),
            make_pair::<MachineType, Ptr<TNode<RawPtrT>>, _, _, MachineType, TNode<RawPtrT>>(
                MachineType::Pointer(),
                dest_ptr,
            ),
            make_pair::<MachineType, Ptr<TNode<RawPtrT>>, _, _, MachineType, TNode<RawPtrT>>(
                MachineType::Pointer(),
                src_ptr,
            ),
            make_pair::<MachineType, Ptr<TNode<UintPtrT>>, _, _, MachineType, TNode<UintPtrT>>(
                MachineType::UintPtr(),
                byte_length,
            ),
        );
    }

    pub unsafe fn call_c_memset(&self, dest_ptr: TNode<RawPtrT>, value: TNode<IntPtrT>, length: TNode<UintPtrT>) {
        let memset = self.external_constant(ExternalReference::libc_memset_function());
        self.call_c_function_with_3_cargs::<RawPtrT, IntPtrT, UintPtrT>(
            memset.to_node_ptr(),
            optional_3::from_value(MachineType::AnyTagged()),
            make_pair::<MachineType, Ptr<TNode<RawPtrT>>, _, _, MachineType, TNode<RawPtrT>>(
                MachineType::Pointer(),
                dest_ptr,
            ),
            make_pair::<MachineType, Ptr<TNode<IntPtrT>>, _, _, MachineType, TNode<IntPtrT>>(
                MachineType::IntPtr(),
                value,
            ),
            make_pair::<MachineType, Ptr<TNode<UintPtrT>>, _, _, MachineType, TNode<UintPtrT>>(
                MachineType::UintPtr(),
                length,
            ),
        );
    }

    pub unsafe fn call_c_copy_fast_number_js_array_elements_to_typed_array(
        &self,
        context: TNode<Context>,
        source: TNode<JSArray>,
        dest: TNode<JSTypedArray>,
        source_length: TNode<UintPtrT>,
        offset: TNode<UintPtrT>,
    ) {
        let f = self.external_constant(ExternalReference::copy_fast_number_jsarray_elements_to_typed_array());
        self.call_c_function_with_5_cargs::<Context, JSArray, JSTypedArray, UintPtrT, UintPtrT>(
            f.to_node_ptr(),
            optional_3::from_value(MachineType::AnyTagged()),
            make_pair::<MachineType, Ptr<TNode<Context>>, _, _, MachineType, TNode<Context>>(
                MachineType::AnyTagged(),
                context,
            ),
            make_pair::<MachineType, Ptr<TNode<JSArray>>, _, _, MachineType, TNode<JSArray>>(
                MachineType::AnyTagged(),
                source,
            ),
            make_pair::<MachineType, Ptr<TNode<JSTypedArray>>, _, _, MachineType, TNode<JSTypedArray>>(
                MachineType::AnyTagged(),
                dest,
            ),
            make_pair::<MachineType, Ptr<TNode<UintPtrT>>, _, _, MachineType, TNode<UintPtrT>>(
                MachineType::UintPtr(),
                source_length,
            ),
            make_pair::<MachineType, Ptr<TNode<UintPtrT>>, _, _, MachineType, TNode<UintPtrT>>(
                MachineType::UintPtr(),
                offset,
            ),
        );
    }

    pub unsafe fn call_c_copy_typed_array_elements_to_typed_array(
        &self,
        source: TNode<JSTypedArray>,
        dest: TNode<JSTypedArray>,
        source_length: TNode<UintPtrT>,
        offset: TNode<UintPtrT>,
    ) {
        let f = self.external_constant(ExternalReference::copy_typed_array_elements_to_typed_array());
        self.call_c_function_with_4_cargs::<JSTypedArray, JSTypedArray, UintPtrT, UintPtrT>(
            f.to_node_ptr(),
            optional_3::from_value(MachineType::AnyTagged()),
            make_pair::<MachineType, Ptr<TNode<JSTypedArray>>, _, _, MachineType, TNode<JSTypedArray>>(
                MachineType::AnyTagged(),
                source,
            ),
            make_pair::<MachineType, Ptr<TNode<JSTypedArray>>, _, _, MachineType, TNode<JSTypedArray>>(
                MachineType::AnyTagged(),
                dest,
            ),
            make_pair::<MachineType, Ptr<TNode<UintPtrT>>, _, _, MachineType, TNode<UintPtrT>>(
                MachineType::UintPtr(),
                source_length,
            ),
            make_pair::<MachineType, Ptr<TNode<UintPtrT>>, _, _, MachineType, TNode<UintPtrT>>(
                MachineType::UintPtr(),
                offset,
            ),
        );
    }

    pub unsafe fn call_c_copy_typed_array_elements_slice(
        &self,
        source: TNode<JSTypedArray>,
        dest: TNode<JSTypedArray>,
        start: TNode<UintPtrT>,
        end: TNode<UintPtrT>,
    ) {
        let f = self.external_constant(ExternalReference::copy_typed_array_elements_slice());
        self.call_c_function_with_4_cargs::<JSTypedArray, JSTypedArray, UintPtrT, UintPtrT>(
            f.to_node_ptr(),
            optional_3::from_value(MachineType::AnyTagged()),
            make_pair::<MachineType, Ptr<TNode<JSTypedArray>>, _, _, MachineType, TNode<JSTypedArray>>(
                MachineType::AnyTagged(),
                source,
            ),
            make_pair::<MachineType, Ptr<TNode<JSTypedArray>>, _, _, MachineType, TNode<JSTypedArray>>(
                MachineType::AnyTagged(),
                dest,
            ),
            make_pair::<MachineType, Ptr<TNode<UintPtrT>>, _, _, MachineType, TNode<UintPtrT>>(
                MachineType::UintPtr(),
                start,
            ),
            make_pair::<MachineType, Ptr<TNode<UintPtrT>>, _, _, MachineType, TNode<UintPtrT>>(
                MachineType::UintPtr(),
                end,
            ),
        );
    }

    pub unsafe fn dispatch_typed_array_by_elements_kind(
        &self,
        elements_kind: TNode<Word32T>,
        case_function: Ptr<function_7<u8, i32>>,
    ) {
        rt::object!(
            next = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_unknown_type =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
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
            if_uint8array =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_int8array =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_uint16array =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_int16array =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_uint32array =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_int32array =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_biguint64array =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_bigint64array =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_uint8_clampedarray =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_float32array =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_float64array =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_float16array =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_rab_gsab_uint8array =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_rab_gsab_int8array =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_rab_gsab_uint16array =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_rab_gsab_int16array =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_rab_gsab_uint32array =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_rab_gsab_int32array =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_rab_gsab_biguint64array =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_rab_gsab_bigint64array =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_rab_gsab_uint8_clampedarray =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_rab_gsab_float32array =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_rab_gsab_float64array =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_rab_gsab_float16array =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        let mut elements_kind_labels: [Ptr<CodeAssemblerLabel>; 24] = [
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
        self.switch_i32(
            elements_kind.to_node_ptr(),
            if_unknown_type,
            elements_kinds.p().cast(),
            elements_kind_labels.p().cast(),
            arraysize!(elements_kinds),
        );
        self.bind(if_uint8array);
        case_function.call(
            ElementsKind::UINT8_ELEMENTS,
            size_of::<u8>() as i32,
            ContextField::UINT8_ARRAY_FUN_INDEX as i32,
        );
        self.goto(next);
        self.bind(if_int8array);
        case_function.call(
            ElementsKind::INT8_ELEMENTS,
            size_of::<i8>() as i32,
            ContextField::INT8_ARRAY_FUN_INDEX as i32,
        );
        self.goto(next);
        self.bind(if_uint16array);
        case_function.call(
            ElementsKind::UINT16_ELEMENTS,
            size_of::<u16>() as i32,
            ContextField::UINT16_ARRAY_FUN_INDEX as i32,
        );
        self.goto(next);
        self.bind(if_int16array);
        case_function.call(
            ElementsKind::INT16_ELEMENTS,
            size_of::<i16>() as i32,
            ContextField::INT16_ARRAY_FUN_INDEX as i32,
        );
        self.goto(next);
        self.bind(if_uint32array);
        case_function.call(
            ElementsKind::UINT32_ELEMENTS,
            size_of::<u32>() as i32,
            ContextField::UINT32_ARRAY_FUN_INDEX as i32,
        );
        self.goto(next);
        self.bind(if_int32array);
        case_function.call(
            ElementsKind::INT32_ELEMENTS,
            size_of::<i32>() as i32,
            ContextField::INT32_ARRAY_FUN_INDEX as i32,
        );
        self.goto(next);
        self.bind(if_biguint64array);
        case_function.call(
            ElementsKind::BIGUINT64_ELEMENTS,
            size_of::<usize>() as i32,
            ContextField::BIGUINT64_ARRAY_FUN_INDEX as i32,
        );
        self.goto(next);
        self.bind(if_bigint64array);
        case_function.call(
            ElementsKind::BIGINT64_ELEMENTS,
            size_of::<isize>() as i32,
            ContextField::BIGINT64_ARRAY_FUN_INDEX as i32,
        );
        self.goto(next);
        self.bind(if_uint8_clampedarray);
        case_function.call(
            ElementsKind::UINT8_CLAMPED_ELEMENTS,
            size_of::<u8>() as i32,
            ContextField::UINT8_CLAMPED_ARRAY_FUN_INDEX as i32,
        );
        self.goto(next);
        self.bind(if_float32array);
        case_function.call(
            ElementsKind::FLOAT32_ELEMENTS,
            size_of::<f32>() as i32,
            ContextField::FLOAT32_ARRAY_FUN_INDEX as i32,
        );
        self.goto(next);
        self.bind(if_float64array);
        case_function.call(
            ElementsKind::FLOAT64_ELEMENTS,
            size_of::<f64>() as i32,
            ContextField::FLOAT64_ARRAY_FUN_INDEX as i32,
        );
        self.goto(next);
        self.bind(if_float16array);
        case_function.call(
            ElementsKind::FLOAT16_ELEMENTS,
            size_of::<u16>() as i32,
            ContextField::FLOAT16_ARRAY_FUN_INDEX as i32,
        );
        self.goto(next);
        self.bind(if_rab_gsab_uint8array);
        case_function.call(
            ElementsKind::RAB_GSAB_UINT8_ELEMENTS,
            size_of::<u8>() as i32,
            ContextField::UINT8_ARRAY_FUN_INDEX as i32,
        );
        self.goto(next);
        self.bind(if_rab_gsab_int8array);
        case_function.call(
            ElementsKind::RAB_GSAB_INT8_ELEMENTS,
            size_of::<i8>() as i32,
            ContextField::INT8_ARRAY_FUN_INDEX as i32,
        );
        self.goto(next);
        self.bind(if_rab_gsab_uint16array);
        case_function.call(
            ElementsKind::RAB_GSAB_UINT16_ELEMENTS,
            size_of::<u16>() as i32,
            ContextField::UINT16_ARRAY_FUN_INDEX as i32,
        );
        self.goto(next);
        self.bind(if_rab_gsab_int16array);
        case_function.call(
            ElementsKind::RAB_GSAB_INT16_ELEMENTS,
            size_of::<i16>() as i32,
            ContextField::INT16_ARRAY_FUN_INDEX as i32,
        );
        self.goto(next);
        self.bind(if_rab_gsab_uint32array);
        case_function.call(
            ElementsKind::RAB_GSAB_UINT32_ELEMENTS,
            size_of::<u32>() as i32,
            ContextField::UINT32_ARRAY_FUN_INDEX as i32,
        );
        self.goto(next);
        self.bind(if_rab_gsab_int32array);
        case_function.call(
            ElementsKind::RAB_GSAB_INT32_ELEMENTS,
            size_of::<i32>() as i32,
            ContextField::INT32_ARRAY_FUN_INDEX as i32,
        );
        self.goto(next);
        self.bind(if_rab_gsab_biguint64array);
        case_function.call(
            ElementsKind::RAB_GSAB_BIGUINT64_ELEMENTS,
            size_of::<usize>() as i32,
            ContextField::BIGUINT64_ARRAY_FUN_INDEX as i32,
        );
        self.goto(next);
        self.bind(if_rab_gsab_bigint64array);
        case_function.call(
            ElementsKind::RAB_GSAB_BIGINT64_ELEMENTS,
            size_of::<isize>() as i32,
            ContextField::BIGINT64_ARRAY_FUN_INDEX as i32,
        );
        self.goto(next);
        self.bind(if_rab_gsab_uint8_clampedarray);
        case_function.call(
            ElementsKind::RAB_GSAB_UINT8_CLAMPED_ELEMENTS,
            size_of::<u8>() as i32,
            ContextField::UINT8_CLAMPED_ARRAY_FUN_INDEX as i32,
        );
        self.goto(next);
        self.bind(if_rab_gsab_float32array);
        case_function.call(
            ElementsKind::RAB_GSAB_FLOAT32_ELEMENTS,
            size_of::<f32>() as i32,
            ContextField::FLOAT32_ARRAY_FUN_INDEX as i32,
        );
        self.goto(next);
        self.bind(if_rab_gsab_float64array);
        case_function.call(
            ElementsKind::RAB_GSAB_FLOAT64_ELEMENTS,
            size_of::<f64>() as i32,
            ContextField::FLOAT64_ARRAY_FUN_INDEX as i32,
        );
        self.goto(next);
        self.bind(if_rab_gsab_float16array);
        case_function.call(
            ElementsKind::RAB_GSAB_FLOAT16_ELEMENTS,
            size_of::<u16>() as i32,
            ContextField::FLOAT16_ARRAY_FUN_INDEX as i32,
        );
        self.goto(next);
        self.bind(if_unknown_type);
        self.unreachable();
        self.bind(next);
    }

    pub unsafe fn set_js_typed_array_on_heap_data_ptr(
        &self,
        holder: TNode<JSTypedArray>,
        base: TNode<ByteArray>,
        mut offset: TNode<UintPtrT>,
    ) {
        offset = self.uint_ptr_add(
            self.uint_ptr_constant(ByteArray::offset_of_data_start().wrapping_sub(HEAP_OBJECT_TAG) as usize),
            offset,
        );
        let full_base = self.signed_word_t(TNode::from_t_node_int_ptr_t(
            self.bitcast_tagged_to_word(TNode::from_t_node_byte_array(base)),
        ));
        let compressed_base = self.truncate_int_ptr_to_int32(full_base);
        // TODO(v8:9706): Add a way to directly use ROOT_REGISTER value.
        let ptr_compr_cage_base = self.int_ptr_sub(
            full_base,
            self.signed_word_t(TNode::from_t_node_uint_ptr_t(
                self.change_uint32_to_word(TNode::from_t_node_int32_t(compressed_base)),
            )),
        );
        // Add JSTypedArray::external_pointer_compensation_for_on_heap_array() to offset.
        // See JSTypedArray::init_on_heap_data_ptr_after_deserialization().
        rt::dcheck!(
            CodeAssembler::isolate(self).cage_base()
                == JSTypedArray::external_pointer_compensation_for_on_heap_array(PtrComprCageBase::from_isolate(
                    CodeAssembler::isolate(self)
                ))
        );
        offset = self.unsigned_word_t(self.int_ptr_add_word_t(
            TNode::from_t_node_uint_ptr_t(offset),
            TNode::from_t_node_int_ptr_t(ptr_compr_cage_base),
        ));
        self.base_torque_generated_exported_macros_assembler
            .StoreJSTypedArrayBasePointer(holder, TNode::from_t_node_byte_array(base));
        self.store_js_typed_array_external_pointer_ptr(holder, self.reinterpret_cast::<RawPtrT>(offset.to_node_ptr()));
    }

    pub unsafe fn set_js_typed_array_off_heap_data_ptr(
        &self,
        holder: TNode<JSTypedArray>,
        mut base: TNode<RawPtrT>,
        offset: TNode<UintPtrT>,
    ) {
        self.store_object_field_no_write_barrier_i32::<Smi, { MachineRepresentationOf::<Smi>::VALUE as u8 }>(
            TNode::from_t_node_js_typed_array(holder),
            offset_of!(JSTypedArray, base_pointer) as i32,
            self.smi_constant_i32(0),
        );
        base = self.raw_ptr_add(base, self.signed_word_t(TNode::from_t_node_uint_ptr_t(offset)));
        self.store_js_typed_array_external_pointer_ptr(holder, base);
    }

    pub unsafe fn store_js_typed_array_element_from_numeric(
        &self,
        context: TNode<Context>,
        typed_array: TNode<JSTypedArray>,
        index: TNode<UintPtrT>,
        value: TNode<Numeric>,
        elements_kind: ElementsKind,
    ) {
        let data_ptr = self.load_js_typed_array_data_ptr(typed_array);
        match elements_kind {
            ElementsKind::UINT8_ELEMENTS
            | ElementsKind::UINT8_CLAMPED_ELEMENTS
            | ElementsKind::INT8_ELEMENTS
            | ElementsKind::UINT16_ELEMENTS
            | ElementsKind::INT16_ELEMENTS => {
                self.store_element_raw_ptr_t::<UintPtrT, Int32T>(
                    data_ptr,
                    elements_kind,
                    index,
                    self.smi_to_int32(cast!(self, value, Numeric, Smi)),
                );
            }
            ElementsKind::UINT32_ELEMENTS | ElementsKind::INT32_ELEMENTS => {
                self.store_element_raw_ptr_t::<UintPtrT, Word32T>(
                    data_ptr,
                    elements_kind,
                    index,
                    self.truncate_tagged_to_word32(context, TNode::from_t_node_numeric(value)),
                );
            }
            ElementsKind::FLOAT16_ELEMENTS => {
                self.store_element_raw_ptr_t::<UintPtrT, Float16RawBitsT>(
                    data_ptr,
                    elements_kind,
                    index,
                    self.truncate_float64_to_float16(
                        self.load_heap_number_value(cast!(self, value, Numeric, HeapObject)),
                    ),
                );
            }
            ElementsKind::FLOAT32_ELEMENTS => {
                self.store_element_raw_ptr_t::<UintPtrT, Float32T>(
                    data_ptr,
                    elements_kind,
                    index,
                    self.truncate_float64_to_float32(
                        self.load_heap_number_value(cast!(self, value, Numeric, HeapObject)),
                    ),
                );
            }
            ElementsKind::FLOAT64_ELEMENTS => {
                self.store_element_raw_ptr_t::<UintPtrT, Float64T>(
                    data_ptr,
                    elements_kind,
                    index,
                    self.load_heap_number_value(cast!(self, value, Numeric, HeapObject)),
                );
            }
            ElementsKind::BIGUINT64_ELEMENTS | ElementsKind::BIGINT64_ELEMENTS => {
                self.store_element_raw_ptr_t::<UintPtrT, BigInt>(
                    data_ptr,
                    elements_kind,
                    index,
                    self.unchecked_cast_t_node::<BigInt, Numeric>(value),
                );
            }
            _ => {
                unreachable!();
            }
        }
    }

    pub unsafe fn store_js_typed_array_element_from_prepared_value<TValue: Copy>(
        &self,
        context: TNode<Context>,
        typed_array: TNode<JSTypedArray>,
        index: TNode<UintPtrT>,
        prepared_value: TNode<TValue>,
        elements_kind: ElementsKind,
        if_detached_or_immutable_or_out_of_bounds: Ptr<CodeAssemblerLabel>,
    ) where
        CodeStubAssembler: StoreElementTypedArray<RawPtrT, UintPtrT, TValue>,
    {
        // ToNumber/ToBigInt (or other functions called by the upper level) may
        // execute JavaScript code, which could detach the TypedArray's buffer or make
        // the TypedArray out of bounds.
        let length = self.load_js_typed_array_length_and_validate(
            typed_array,
            TypedArrayAccessMode::Write,
            if_detached_or_immutable_or_out_of_bounds,
            optional_3::from_value(self.int32_constant(elements_kind as i32)),
        );
        self.goto_if(
            TNode::from_t_node(self.uint_ptr_greater_than_or_equal(
                TNode::from_t_node_uint_ptr_t(index),
                TNode::from_t_node_uint_ptr_t(length),
            )),
            if_detached_or_immutable_or_out_of_bounds,
            GotoHint::None,
        );
        let data_ptr = self.load_js_typed_array_data_ptr(typed_array);
        self.store_element_raw_ptr_t::<UintPtrT, TValue>(data_ptr, elements_kind, index, prepared_value);
    }

    pub unsafe fn store_js_typed_array_element_from_tagged(
        &self,
        context: TNode<Context>,
        typed_array: TNode<JSTypedArray>,
        index: TNode<UintPtrT>,
        value: TNode<Object>,
        elements_kind: ElementsKind,
        if_detached_or_immutable_or_out_of_bounds: Ptr<CodeAssemblerLabel>,
    ) {
        match elements_kind {
            ElementsKind::UINT8_ELEMENTS
            | ElementsKind::INT8_ELEMENTS
            | ElementsKind::UINT16_ELEMENTS
            | ElementsKind::INT16_ELEMENTS
            | ElementsKind::UINT32_ELEMENTS
            | ElementsKind::INT32_ELEMENTS
            | ElementsKind::UINT8_CLAMPED_ELEMENTS => {
                let prepared_value = self.prepare_value_for_write_to_typed_array(value, elements_kind, context);
                self.store_js_typed_array_element_from_prepared_value(
                    context,
                    typed_array,
                    index,
                    prepared_value,
                    elements_kind,
                    if_detached_or_immutable_or_out_of_bounds,
                );
            }
            ElementsKind::FLOAT16_ELEMENTS => {
                let prepared_value =
                    self.prepare_value_for_write_to_typed_array_float16_raw_bits_t(value, elements_kind, context);
                self.store_js_typed_array_element_from_prepared_value(
                    context,
                    typed_array,
                    index,
                    prepared_value,
                    elements_kind,
                    if_detached_or_immutable_or_out_of_bounds,
                );
            }
            ElementsKind::FLOAT32_ELEMENTS => {
                let prepared_value =
                    self.prepare_value_for_write_to_typed_array_float32_t(value, elements_kind, context);
                self.store_js_typed_array_element_from_prepared_value(
                    context,
                    typed_array,
                    index,
                    prepared_value,
                    elements_kind,
                    if_detached_or_immutable_or_out_of_bounds,
                );
            }
            ElementsKind::FLOAT64_ELEMENTS => {
                let prepared_value =
                    self.prepare_value_for_write_to_typed_array_float64_t(value, elements_kind, context);
                self.store_js_typed_array_element_from_prepared_value(
                    context,
                    typed_array,
                    index,
                    prepared_value,
                    elements_kind,
                    if_detached_or_immutable_or_out_of_bounds,
                );
            }
            ElementsKind::BIGINT64_ELEMENTS | ElementsKind::BIGUINT64_ELEMENTS => {
                let prepared_value = self.prepare_value_for_write_to_typed_array_bigint(value, elements_kind, context);
                self.store_js_typed_array_element_from_prepared_value(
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
        let state = Ptr::new(state);
        // https://tc39.es/ecma262/#sec-get-%typedarray%.prototype-@@tostringtag
        rt::object!(assembler = TypedArrayPrototypeToStringTagAssembler::construct(state));
        state.set_initial_debug_information(
            c"TypedArrayPrototypeToStringTag".p(),
            c"../../src/builtins/builtins-typed-array-gen.cc".p(),
            648,
        );
        assembler.emit_builtin_prolog(builtin::TypedArrayPrototypeToStringTag);
        assembler.generate_typed_array_prototype_to_string_tag_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedArrayPrototypeToStringTagAssembler {
    pub base: TypedArrayBuiltinsAssembler,
}

rt::derives!(TypedArrayPrototypeToStringTagAssembler, base: TypedArrayBuiltinsAssembler);

impl TypedArrayPrototypeToStringTagAssembler {
    pub unsafe fn generate_typed_array_prototype_to_string_tag_impl(&self) {
        let receiver = self.parameter(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_128::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_737_VALUE.p() }),
        );
        rt::object!(
            if_receiverisheapobject =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            return_undefined =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.branch_integral_t(
            TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(receiver))),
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
            return_uint8array =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.bind(return_uint8array);
        self.return_(TNode::from_t_node_string(self.string_constant(c"Uint8Array".p())));
        rt::object!(
            return_int8array =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.bind(return_int8array);
        self.return_(TNode::from_t_node_string(self.string_constant(c"Int8Array".p())));
        rt::object!(
            return_uint16array =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.bind(return_uint16array);
        self.return_(TNode::from_t_node_string(self.string_constant(c"Uint16Array".p())));
        rt::object!(
            return_int16array =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.bind(return_int16array);
        self.return_(TNode::from_t_node_string(self.string_constant(c"Int16Array".p())));
        rt::object!(
            return_uint32array =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.bind(return_uint32array);
        self.return_(TNode::from_t_node_string(self.string_constant(c"Uint32Array".p())));
        rt::object!(
            return_int32array =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.bind(return_int32array);
        self.return_(TNode::from_t_node_string(self.string_constant(c"Int32Array".p())));
        rt::object!(
            return_biguint64array =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.bind(return_biguint64array);
        self.return_(TNode::from_t_node_string(self.string_constant(c"BigUint64Array".p())));
        rt::object!(
            return_bigint64array =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.bind(return_bigint64array);
        self.return_(TNode::from_t_node_string(self.string_constant(c"BigInt64Array".p())));
        rt::object!(
            return_uint8_clampedarray =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.bind(return_uint8_clampedarray);
        self.return_(TNode::from_t_node_string(self.string_constant(c"Uint8ClampedArray".p())));
        rt::object!(
            return_float32array =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.bind(return_float32array);
        self.return_(TNode::from_t_node_string(self.string_constant(c"Float32Array".p())));
        rt::object!(
            return_float64array =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.bind(return_float64array);
        self.return_(TNode::from_t_node_string(self.string_constant(c"Float64Array".p())));
        rt::object!(
            return_float16array =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.bind(return_float16array);
        self.return_(TNode::from_t_node_string(self.string_constant(c"Float16Array".p())));
        // clang-format off
        // The TYPED_ARRAYS macro is invoked twice because while the RAB/GSAB-backed
        // TAs have distinct ElementsKinds internally, they have the same "class"
        // name for toString output.
        let mut elements_kind_labels: [Ptr<CodeAssemblerLabel>; 24] = [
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
        self.bind(if_receiverisheapobject);
        let receiver_heap_object = cast!(self, receiver, Object, HeapObject);
        let elements_kind = self.int32_sub(
            self.load_elements_kind(receiver_heap_object),
            self.int32_constant(ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32),
        );
        self.switch_i32(
            elements_kind.to_node_ptr(),
            return_undefined,
            elements_kinds.p().cast(),
            elements_kind_labels.p().cast(),
            typed_elements_kind_count,
        );
        self.bind(return_undefined);
        self.return_(TNode::from_t_node_undefined_read_only(self.undefined_constant()));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TypedArrayBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_128,
        loc: SourceLocation,
    ) -> TNode<Object> {
        // https://tc39.es/ecma262/#sec-get-%typedarray%.prototype-@@tostringtag
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        TypedArrayBuiltinsAssembler::construct(self, state);
        // https://tc39.es/ecma262/#sec-get-%typedarray%.prototype-@@tostringtag
    }
}

impl rt::Destroy for TypedArrayPrototypeToStringTagAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut TypedArrayPrototypeToStringTagAssembler) {
        TypedArrayPrototypeToStringTagAssembler::destroy(&*this)
    }
}
