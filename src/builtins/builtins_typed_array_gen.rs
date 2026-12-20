// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-typed-array-gen.cc, src/builtins/builtins-typed-array-gen.h

use crate::builtin_definitions::builtin;
use crate::gen_::torque_generated::csa_types::TorqueStructTypedArrayElementsInfo;
use crate::gen_::torque_generated::exported_macros_assembler::TorqueGeneratedExportedMacrosAssembler;
use crate::include::v8_internal::kHeapObjectTag;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__functional::function::__Cr_function_c4f7d;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__utility::pair::__Cr_make_pair_T_T_525_9be21;
use crate::lib::source_location::source_location;
use crate::src::base::bit_field::{base_kShift_185f4, base_kShift_41d33};
use crate::src::base::flags::Flags;
use crate::src::base::logging::V8_Fatal;
use crate::src::builtins::builtins::Generate;
use crate::src::builtins::builtins_descriptors::{
    Builtin_TypedArrayBaseConstructor_InterfaceDescriptor,
    Builtin_TypedArrayBaseConstructor_InterfaceDescriptor_ParameterIndices,
    Builtin_TypedArrayConstructor_InterfaceDescriptor,
    Builtin_TypedArrayConstructor_InterfaceDescriptor_ParameterIndices,
    Builtin_TypedArrayPrototypeByteLength_InterfaceDescriptor,
    Builtin_TypedArrayPrototypeByteLength_InterfaceDescriptor_ParameterIndices,
    Builtin_TypedArrayPrototypeByteOffset_InterfaceDescriptor,
    Builtin_TypedArrayPrototypeByteOffset_InterfaceDescriptor_ParameterIndices,
    Builtin_TypedArrayPrototypeLength_InterfaceDescriptor,
    Builtin_TypedArrayPrototypeLength_InterfaceDescriptor_ParameterIndices,
    Builtin_TypedArrayPrototypeToStringTag_InterfaceDescriptor,
    Builtin_TypedArrayPrototypeToStringTag_InterfaceDescriptor_ParameterIndices,
};
use crate::src::builtins::copies::lib::source_location::{
    __Cr_source_location___impl_value_0eb55, __Cr_source_location___impl_value_10545,
    __Cr_source_location___impl_value_1ea7b, __Cr_source_location___impl_value_24d4f,
    __Cr_source_location___impl_value_3dc9f, __Cr_source_location___impl_value_3f8a0,
    __Cr_source_location___impl_value_56713, __Cr_source_location___impl_value_8f472,
    __Cr_source_location___impl_value_99d7c, __Cr_source_location___impl_value_ae847,
    __Cr_source_location___impl_value_c4700, __Cr_source_location___impl_value_f1fee,
};
use crate::src::builtins::copies::src::codegen::tnode::{
    PhiMachineRepresentationOf_IntPtrT, PhiMachineRepresentationOf_Map, internal_value_7e54b,
};
use crate::src::codegen::code_stub_assembler::{CodeStubArguments, CodeStubAssembler, code_stub_assembler_allocation_flag};
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::tnode::{
    BoolT, ExternalPointerHandleT, Float16RawBitsT, Float32T, Float64T, Int32T, IntPtrT, IntegralT,
    PhiMachineRepresentationOf_UintPtrT, RawPtrT, TNode, TNode_Union_ByteArray_Smi, UintPtrT, Word32T, WordT,
    internal_MachineRepresentationOf_01265, internal_value_39b55,
};
use crate::src::common::globals::{TypedArrayAccessMode, branch_hint, goto_hint, kTaggedSize, typed_array_access_mode};
use crate::src::common::message_template::message_template;
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerLabel, CodeAssemblerState, CodeAssembler_CheckedNode, TypedCodeAssemblerVariable,
};
use crate::src::objects::bigint::BigInt;
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::elements_kind::{
    BIGINT64_ELEMENTS, BIGUINT64_ELEMENTS, ElementsKind, ElementsKindToShiftSize,
    FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND, FIRST_RAB_GSAB_FIXED_TYPED_ARRAY_ELEMENTS_KIND, FLOAT16_ELEMENTS,
    FLOAT32_ELEMENTS, FLOAT64_ELEMENTS, INT16_ELEMENTS, INT32_ELEMENTS, INT8_ELEMENTS,
    LAST_FIXED_TYPED_ARRAY_ELEMENTS_KIND, LAST_RAB_GSAB_FIXED_TYPED_ARRAY_ELEMENTS_KIND, RAB_GSAB_BIGINT64_ELEMENTS,
    RAB_GSAB_BIGUINT64_ELEMENTS, RAB_GSAB_FLOAT16_ELEMENTS, RAB_GSAB_FLOAT32_ELEMENTS, RAB_GSAB_FLOAT64_ELEMENTS,
    RAB_GSAB_INT16_ELEMENTS, RAB_GSAB_INT32_ELEMENTS, RAB_GSAB_INT8_ELEMENTS, RAB_GSAB_UINT16_ELEMENTS,
    RAB_GSAB_UINT32_ELEMENTS, RAB_GSAB_UINT8_CLAMPED_ELEMENTS, RAB_GSAB_UINT8_ELEMENTS, UINT16_ELEMENTS,
    UINT32_ELEMENTS, UINT8_CLAMPED_ELEMENTS, UINT8_ELEMENTS,
};
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::fixed_primitive_array::ByteArray;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_array_buffer::{JSArrayBuffer, JSArrayBufferView, JSTypedArray};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSAPIObjectWithEmbedderSlots, JSObject};
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::Undefined;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::ReadOnly;
use crate::src::objects::union::{JSAny, MaybeObject, Numeric, internal_Union_e13b5};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::runtime::runtime::Runtime;
use rt::offset_of;

impl TypedArrayBuiltinsAssembler {
    // -----------------------------------------------------------------------------
    // ES6 section 22.2 TypedArray Objects

    /// Sets the embedder fields to 0 for a TypedArray which is under construction.
    pub unsafe fn SetupTypedArrayEmbedderFields(this: *mut Self, holder: TNode<JSTypedArray>) {
        CodeStubAssembler::InitializeJSAPIObjectWithEmbedderSlotsCppHeapWrapperPtr(
            this as *mut CodeStubAssembler,
            TNode::<JSAPIObjectWithEmbedderSlots>::new_T::<JSTypedArray>(holder),
        );
        let mut offset = JSTypedArray::kHeaderSize;
        while offset < JSTypedArray::kSizeWithEmbedderFields {
            // TODO(v8:10391, saelo): Handle external pointers in EmbedderDataSlot
            CodeStubAssembler::StoreObjectField(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::new_T::<JSTypedArray>(holder),
                offset,
                CodeAssembler::SmiConstant(&raw mut (*this).base.base_CodeAssembler, 0),
            );
            offset = offset.wrapping_add(kTaggedSize);
        }
    }

    /// Allocate a new ArrayBuffer and initialize it with empty properties and
    /// elements.
    /// TODO(bmeurer,v8:4153): Rename this and maybe fix up the implementation a bit.
    pub unsafe fn AllocateEmptyOnHeapBuffer(this: *mut Self, context: TNode<Context>) -> TNode<JSArrayBuffer> {
        let native_context = CodeStubAssembler::LoadNativeContext(this as *mut CodeStubAssembler, context);
        let map = <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Map(&mut CodeAssembler::Cast_T::<Object>(
            &raw mut (*this).base.base_CodeAssembler,
            TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                TNode::<Context>::new_T::<NativeContext>(native_context),
                Context::ARRAY_BUFFER_MAP_INDEX as i32,
            ),
            rt::EMPTY.as_ptr(),
        ));
        let empty_fixed_array = TNode::<FixedArray>::new_T::<ReadOnly<FixedArray>>(
            CodeStubAssembler::EmptyFixedArrayConstant(this as *mut CodeStubAssembler),
        );
        let buffer = CodeAssembler::UncheckedCast::<HeapObject, JSArrayBuffer>(
            &raw mut (*this).base.base_CodeAssembler,
            CodeStubAssembler::Allocate(
                this as *mut CodeStubAssembler,
                JSArrayBuffer::kSizeWithEmbedderFields,
                <Flags<u8>>::base_new_T_a7beb(code_stub_assembler_allocation_flag::kNone),
            ),
        );
        CodeStubAssembler::StoreMapNoWriteBarrier_TNode_Map(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::new_T::<JSArrayBuffer>(buffer),
            map,
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier::<FixedArray, { internal_value_39b55 }>(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::new_T::<JSArrayBuffer>(buffer),
            offset_of!(JSArray, base.base.properties_or_hash_) as i32,
            empty_fixed_array,
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier::<FixedArray, { internal_value_39b55 }>(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::new_T::<JSArrayBuffer>(buffer),
            offset_of!(JSObject, elements_) as i32,
            empty_fixed_array,
        );
        let bitfield_value: i32 = (1 << base_kShift_185f4) | (1 << base_kShift_41d33);
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier::<Int32T, { internal_value_7e54b }>(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::new_T::<JSArrayBuffer>(buffer),
            offset_of!(JSArrayBuffer, bit_field_) as i32,
            CodeAssembler::Int32Constant(&raw mut (*this).base.base_CodeAssembler, bitfield_value),
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier::<
            Smi,
            { internal_MachineRepresentationOf_01265::<Smi>::value },
        >(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::new_T::<JSArrayBuffer>(buffer),
            offset_of!(JSArrayBuffer, views_or_detach_key_) as i32,
            CodeAssembler::SmiConstant(&raw mut (*this).base.base_CodeAssembler, JSArrayBuffer::kNoView.value()),
        );
        CodeStubAssembler::StoreBoundedSizeToObject(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::new_T::<JSArrayBuffer>(buffer),
            offset_of!(JSArrayBuffer, raw_byte_length_) as i32,
            CodeAssembler::UintPtrConstant(&raw mut (*this).base.base_CodeAssembler, 0),
        );
        CodeStubAssembler::StoreBoundedSizeToObject(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::new_T::<JSArrayBuffer>(buffer),
            offset_of!(JSArrayBuffer, raw_max_byte_length_) as i32,
            CodeAssembler::UintPtrConstant(&raw mut (*this).base.base_CodeAssembler, 0),
        );
        CodeStubAssembler::StoreSandboxedPointerToObject(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::new_T::<JSArrayBuffer>(buffer),
            offset_of!(JSArrayBuffer, backing_store_) as i32,
            CodeStubAssembler::EmptyBackingStoreBufferConstant(this as *mut CodeStubAssembler),
        );
        // When pointer compression is enabled, the extension slot contains a
        // (lazily-initialized) external pointer handle.
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier::<ExternalPointerHandleT, { internal_value_7e54b }>(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::new_T::<JSArrayBuffer>(buffer),
            offset_of!(JSArrayBuffer, extension_) as i32,
            CodeAssembler::ExternalPointerHandleNullConstant(&raw mut (*this).base.base_CodeAssembler),
        );
        CodeStubAssembler::InitializeJSAPIObjectWithEmbedderSlotsCppHeapWrapperPtr(
            this as *mut CodeStubAssembler,
            TNode::<JSAPIObjectWithEmbedderSlots>::new_T::<JSArrayBuffer>(buffer),
        );
        let mut offset = JSArrayBuffer::kHeaderSize;
        while offset < JSArrayBuffer::kSizeWithEmbedderFields {
            // TODO(v8:10391, saelo): Handle external pointers in EmbedderDataSlot
            CodeStubAssembler::StoreObjectFieldNoWriteBarrier::<
                Smi,
                { internal_MachineRepresentationOf_01265::<Smi>::value },
            >(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::new_T::<JSArrayBuffer>(buffer),
                offset,
                CodeAssembler::SmiConstant(&raw mut (*this).base.base_CodeAssembler, 0),
            );
            offset = offset.wrapping_add(kTaggedSize);
        }
        buffer
    }
}

impl Generate {
    pub unsafe fn TypedArrayBaseConstructor(state: *mut CodeAssemblerState) {
        rt::local!(assembler, TypedArrayBaseConstructorAssembler);
        TypedArrayBaseConstructorAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"TypedArrayBaseConstructor".as_ptr(),
            c"../../src/builtins/builtins-typed-array-gen.cc".as_ptr(),
            99,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base, builtin::TypedArrayBaseConstructor);
        TypedArrayBaseConstructorAssembler::GenerateTypedArrayBaseConstructorImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedArrayBaseConstructorAssembler {
    pub base: TypedArrayBuiltinsAssembler,
}

impl rt::Destroy for TypedArrayBaseConstructorAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut TypedArrayBaseConstructorAssembler) { TypedArrayBaseConstructorAssembler::dtor(this) }
}

impl TypedArrayBaseConstructorAssembler {
    pub unsafe fn GenerateTypedArrayBaseConstructorImpl(this: *mut Self) {
        let context = Self::Parameter_Context(
            this,
            Builtin_TypedArrayBaseConstructor_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_8f472.p() }),
        );
        CodeStubAssembler::ThrowTypeError(
            &raw mut (*this).base.base,
            context,
            message_template::kConstructAbstractClass,
            c"TypedArray".as_ptr(),
            std::ptr::null::<i8>(),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_TypedArrayBaseConstructor_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        TypedArrayBuiltinsAssembler::ctor(this as *mut TypedArrayBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TypedArrayBuiltinsAssembler::dtor(this as *mut TypedArrayBuiltinsAssembler); }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-typedarray-constructors
    pub unsafe fn TypedArrayConstructor(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-typedarray-constructors
        rt::local!(assembler, TypedArrayConstructorAssembler);
        TypedArrayConstructorAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"TypedArrayConstructor".as_ptr(),
            c"../../src/builtins/builtins-typed-array-gen.cc".as_ptr(),
            106,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base, builtin::TypedArrayConstructor);
        TypedArrayConstructorAssembler::GenerateTypedArrayConstructorImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedArrayConstructorAssembler {
    pub base: TypedArrayBuiltinsAssembler,
}

impl rt::Destroy for TypedArrayConstructorAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut TypedArrayConstructorAssembler) { TypedArrayConstructorAssembler::dtor(this) }
}

impl TypedArrayConstructorAssembler {
    pub unsafe fn GenerateTypedArrayConstructorImpl(this: *mut Self) {
        let context = Self::Parameter_Context(
            this,
            Builtin_TypedArrayConstructor_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_99d7c.p() }),
        );
        let target = Self::Parameter_JSFunction(
            this,
            Builtin_TypedArrayConstructor_InterfaceDescriptor::kJSTarget,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_10545.p() }),
        );
        let new_target = Self::Parameter_Object(
            this,
            Builtin_TypedArrayConstructor_InterfaceDescriptor::kJSNewTarget,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_56713.p() }),
        );
        let argc = CodeAssembler::ChangeInt32ToIntPtr(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<Word32T>::new_T::<Int32T>(Self::UncheckedParameter_Int32T(
                this,
                Builtin_TypedArrayConstructor_InterfaceDescriptor::kJSActualArgumentsCount,
            )),
        );
        rt::local!(args, CodeStubArguments);
        CodeStubArguments::ctor_CodeStubAssembler_ptr_TNode_IntPtrT(args, &raw mut (*this).base.base, argc);
        let arg1 = TNode::<Object>::new_T::<JSAny>(CodeStubArguments::GetOptionalArgumentValue(args, 0));
        let arg2 = TNode::<Object>::new_T::<JSAny>(CodeStubArguments::GetOptionalArgumentValue(args, 1));
        let arg3 = TNode::<Object>::new_T::<JSAny>(CodeStubArguments::GetOptionalArgumentValue(args, 2));
        // If NewTarget is undefined, throw a TypeError exception.
        // All the TypedArray constructors have this as the first step:
        // https://tc39.es/ecma262/#sec-typedarray-constructors
        rt::local!(throwtypeerror, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            throwtypeerror,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _throwtypeerror = rt::guard(throwtypeerror);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsUndefined(
                &raw mut (*this).base.base,
                new_target,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c4700.p() }),
            )),
            throwtypeerror,
            goto_hint::kNone,
        );
        let result = CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_T_T_T_1449::<
            JSFunction,
            Object,
            Object,
            Object,
            Object,
            JSAny,
        >(
            &raw mut (*this).base.base.base_CodeAssembler,
            builtin::CreateTypedArray,
            TNode::<Object>::new_T::<Context>(context),
            target,
            new_target,
            arg1,
            arg2,
            arg3,
        );
        CodeStubArguments::PopAndReturn(args, result);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, throwtypeerror);
        let name = <CodeAssembler_CheckedNode<Object, true>>::to_TNode_String_(&mut CodeAssembler::Cast_T::<Object>(
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssembler::CallRuntime_FunctionId_TNode_Object_T_1410::<JSFunction, Object>(
                &raw mut (*this).base.base.base_CodeAssembler,
                Runtime::kGetFunctionName,
                TNode::<Object>::new_T::<Context>(context),
                target,
            ),
            rt::EMPTY.as_ptr(),
        ));
        CodeStubAssembler::ThrowTypeError_optional_TNode_Object(
            &raw mut (*this).base.base,
            context,
            message_template::kConstructorNotFunction,
            __Cr_optional_15d95::<TNode<Object>>::__Cr_new_T_389_224b1::<String_>(name),
            __Cr_optional_15d95::<TNode<Object>>::__Cr_new_nullopt_t_7c9c5(nullopt),
            __Cr_optional_15d95::<TNode<Object>>::__Cr_new_nullopt_t_7c9c5(nullopt),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_TypedArrayConstructor_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        // https://tc39.es/ecma262/#sec-typedarray-constructors
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSFunction(
        this: *mut Self,
        index: Builtin_TypedArrayConstructor_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<JSFunction> {
        // https://tc39.es/ecma262/#sec-typedarray-constructors
        CodeAssembler::Parameter_JSFunction(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Builtin_TypedArrayConstructor_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        // https://tc39.es/ecma262/#sec-typedarray-constructors
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        TypedArrayBuiltinsAssembler::ctor(this as *mut TypedArrayBuiltinsAssembler, state);
        // https://tc39.es/ecma262/#sec-typedarray-constructors
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Int32T(
        this: *mut Self,
        index: Builtin_TypedArrayConstructor_InterfaceDescriptor_ParameterIndices,
    ) -> TNode<Int32T> {
        // https://tc39.es/ecma262/#sec-typedarray-constructors
        CodeAssembler::UncheckedParameter::<Int32T>(&raw mut (*this).base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TypedArrayBuiltinsAssembler::dtor(this as *mut TypedArrayBuiltinsAssembler); }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-get-%typedarray%.prototype.bytelength
    pub unsafe fn TypedArrayPrototypeByteLength(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-get-%typedarray%.prototype.bytelength
        rt::local!(assembler, TypedArrayPrototypeByteLengthAssembler);
        TypedArrayPrototypeByteLengthAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"TypedArrayPrototypeByteLength".as_ptr(),
            c"../../src/builtins/builtins-typed-array-gen.cc".as_ptr(),
            137,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base, builtin::TypedArrayPrototypeByteLength);
        TypedArrayPrototypeByteLengthAssembler::GenerateTypedArrayPrototypeByteLengthImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedArrayPrototypeByteLengthAssembler {
    pub base: TypedArrayBuiltinsAssembler,
}

impl rt::Destroy for TypedArrayPrototypeByteLengthAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut TypedArrayPrototypeByteLengthAssembler) {
        TypedArrayPrototypeByteLengthAssembler::dtor(this)
    }
}

impl TypedArrayPrototypeByteLengthAssembler {
    pub unsafe fn GenerateTypedArrayPrototypeByteLengthImpl(this: *mut Self) {
        let kMethodName: *const i8 = c"get TypedArray.prototype.byteLength".as_ptr();
        let context = Self::Parameter_Context(
            this,
            Builtin_TypedArrayPrototypeByteLength_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f1fee.p() }),
        );
        let receiver = Self::Parameter_Object(
            this,
            Builtin_TypedArrayPrototypeByteLength_InterfaceDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ae847.p() }),
        );
        rt::local!(variable_length, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            variable_length,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _variable_length = rt::guard(variable_length);
        rt::local!(normal, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            normal,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _normal = rt::guard(normal);
        rt::local!(zero, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(zero, &raw mut (*this).base.base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _zero = rt::guard(zero);
        // Check if the {receiver} is actually a JSTypedArray.
        CodeStubAssembler::ThrowIfNotJSTypedArray(&raw mut (*this).base.base, context, receiver, zero, kMethodName);
        let receiver_array =
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSTypedArray(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base.base_CodeAssembler,
                receiver,
                rt::EMPTY.as_ptr(),
            ));
        let receiver_buffer = CodeStubAssembler::LoadJSArrayBufferViewBuffer(
            &raw mut (*this).base.base,
            TNode::<JSArrayBufferView>::new_T::<JSTypedArray>(receiver_array),
        );
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(
                TorqueGeneratedExportedMacrosAssembler::IsVariableLengthJSArrayBufferView(
                    &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
                    TNode::<JSArrayBufferView>::new_T::<JSTypedArray>(receiver_array),
                ),
            ),
            variable_length,
            normal,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, variable_length);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(CodeStubAssembler::ChangeUintPtrToTagged(
                &raw mut (*this).base.base,
                CodeStubAssembler::LoadVariableLengthJSTypedArrayByteLength(
                    &raw mut (*this).base.base,
                    context,
                    receiver_array,
                    receiver_buffer,
                ),
            )),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, normal);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(TorqueGeneratedExportedMacrosAssembler::IsDetachedBuffer(
                &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
                receiver_buffer,
            )),
            zero,
            goto_hint::kNone,
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(CodeStubAssembler::ChangeUintPtrToTagged(
                &raw mut (*this).base.base,
                CodeStubAssembler::LoadJSArrayBufferViewByteLength(
                    &raw mut (*this).base.base,
                    TNode::<JSArrayBufferView>::new_T::<JSTypedArray>(receiver_array),
                ),
            )),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, zero);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<Smi>(CodeAssembler::SmiConstant(&raw mut (*this).base.base.base_CodeAssembler, 0)),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_TypedArrayPrototypeByteLength_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        // https://tc39.es/ecma262/#sec-get-%typedarray%.prototype.bytelength
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Builtin_TypedArrayPrototypeByteLength_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        // https://tc39.es/ecma262/#sec-get-%typedarray%.prototype.bytelength
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        TypedArrayBuiltinsAssembler::ctor(this as *mut TypedArrayBuiltinsAssembler, state);
        // https://tc39.es/ecma262/#sec-get-%typedarray%.prototype.bytelength
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TypedArrayBuiltinsAssembler::dtor(this as *mut TypedArrayBuiltinsAssembler); }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-get-%typedarray%.prototype.byteoffset
    pub unsafe fn TypedArrayPrototypeByteOffset(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-get-%typedarray%.prototype.byteoffset
        rt::local!(assembler, TypedArrayPrototypeByteOffsetAssembler);
        TypedArrayPrototypeByteOffsetAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"TypedArrayPrototypeByteOffset".as_ptr(),
            c"../../src/builtins/builtins-typed-array-gen.cc".as_ptr(),
            171,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base, builtin::TypedArrayPrototypeByteOffset);
        TypedArrayPrototypeByteOffsetAssembler::GenerateTypedArrayPrototypeByteOffsetImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedArrayPrototypeByteOffsetAssembler {
    pub base: TypedArrayBuiltinsAssembler,
}

impl rt::Destroy for TypedArrayPrototypeByteOffsetAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut TypedArrayPrototypeByteOffsetAssembler) {
        TypedArrayPrototypeByteOffsetAssembler::dtor(this)
    }
}

impl TypedArrayPrototypeByteOffsetAssembler {
    pub unsafe fn GenerateTypedArrayPrototypeByteOffsetImpl(this: *mut Self) {
        let kMethodName: *const i8 = c"get TypedArray.prototype.byteOffset".as_ptr();
        let context = Self::Parameter_Context(
            this,
            Builtin_TypedArrayPrototypeByteOffset_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_3dc9f.p() }),
        );
        let receiver = Self::Parameter_Object(
            this,
            Builtin_TypedArrayPrototypeByteOffset_InterfaceDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1ea7b.p() }),
        );
        rt::local!(detached_or_oob, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            detached_or_oob,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _detached_or_oob = rt::guard(detached_or_oob);
        rt::local!(not_detached_nor_oob, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            not_detached_nor_oob,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _not_detached_nor_oob = rt::guard(not_detached_nor_oob);
        // Check if the {receiver} is actually a JSTypedArray.
        CodeStubAssembler::ThrowIfNotJSTypedArray(
            &raw mut (*this).base.base,
            context,
            receiver,
            detached_or_oob,
            kMethodName,
        );
        // Default to zero if the {receiver}s buffer was detached / out of bounds.
        CodeStubAssembler::IsJSArrayBufferViewDetachedOrOutOfBounds(
            &raw mut (*this).base.base,
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSArrayBufferView(
                &mut CodeAssembler::Cast_T::<Object>(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    receiver,
                    rt::EMPTY.as_ptr(),
                ),
            ),
            detached_or_oob,
            not_detached_nor_oob,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, detached_or_oob);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(CodeStubAssembler::ChangeUintPtrToTagged(
                &raw mut (*this).base.base,
                CodeAssembler::UintPtrConstant(&raw mut (*this).base.base.base_CodeAssembler, 0),
            )),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, not_detached_nor_oob);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(CodeStubAssembler::ChangeUintPtrToTagged(
                &raw mut (*this).base.base,
                CodeStubAssembler::LoadJSArrayBufferViewByteOffset(
                    &raw mut (*this).base.base,
                    <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSArrayBufferView(
                        &mut CodeAssembler::Cast_T::<Object>(
                            &raw mut (*this).base.base.base_CodeAssembler,
                            receiver,
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                ),
            )),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_TypedArrayPrototypeByteOffset_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        // https://tc39.es/ecma262/#sec-get-%typedarray%.prototype.byteoffset
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Builtin_TypedArrayPrototypeByteOffset_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        // https://tc39.es/ecma262/#sec-get-%typedarray%.prototype.byteoffset
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        TypedArrayBuiltinsAssembler::ctor(this as *mut TypedArrayBuiltinsAssembler, state);
        // https://tc39.es/ecma262/#sec-get-%typedarray%.prototype.byteoffset
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TypedArrayBuiltinsAssembler::dtor(this as *mut TypedArrayBuiltinsAssembler); }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-get-%typedarray%.prototype.length
    pub unsafe fn TypedArrayPrototypeLength(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-get-%typedarray%.prototype.length
        rt::local!(assembler, TypedArrayPrototypeLengthAssembler);
        TypedArrayPrototypeLengthAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"TypedArrayPrototypeLength".as_ptr(),
            c"../../src/builtins/builtins-typed-array-gen.cc".as_ptr(),
            193,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base, builtin::TypedArrayPrototypeLength);
        TypedArrayPrototypeLengthAssembler::GenerateTypedArrayPrototypeLengthImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedArrayPrototypeLengthAssembler {
    pub base: TypedArrayBuiltinsAssembler,
}

impl rt::Destroy for TypedArrayPrototypeLengthAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut TypedArrayPrototypeLengthAssembler) { TypedArrayPrototypeLengthAssembler::dtor(this) }
}

impl TypedArrayPrototypeLengthAssembler {
    pub unsafe fn GenerateTypedArrayPrototypeLengthImpl(this: *mut Self) {
        let kMethodName: *const i8 = c"get TypedArray.prototype.length".as_ptr();
        let context = Self::Parameter_Context(
            this,
            Builtin_TypedArrayPrototypeLength_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_3f8a0.p() }),
        );
        let receiver = Self::Parameter_Object(
            this,
            Builtin_TypedArrayPrototypeLength_InterfaceDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_0eb55.p() }),
        );
        rt::local!(detached, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            detached,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _detached = rt::guard(detached);
        rt::local!(end, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(end, &raw mut (*this).base.base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _end = rt::guard(end);
        // Check if the {receiver} is actually a JSTypedArray.
        CodeStubAssembler::ThrowIfNotJSTypedArray(&raw mut (*this).base.base, context, receiver, detached, kMethodName);
        let receiver_array =
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSTypedArray(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base.base_CodeAssembler,
                receiver,
                rt::EMPTY.as_ptr(),
            ));
        rt::local!(length, TypedCodeAssemblerVariable<UintPtrT>);
        TypedCodeAssemblerVariable::<UintPtrT>::ctor::<{ PhiMachineRepresentationOf_UintPtrT }>(
            length,
            &raw mut (*this).base.base.base_CodeAssembler,
        );
        let _length = rt::guard(length);
        TypedCodeAssemblerVariable::<UintPtrT>::op_assign(
            length,
            CodeStubAssembler::LoadJSTypedArrayLengthAndValidate(
                &raw mut (*this).base.base,
                receiver_array,
                typed_array_access_mode::kRead,
                detached,
                __Cr_optional_15d95::<TNode<Int32T>>::__Cr_new_nullopt_t_7c9c5(nullopt),
            ),
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(CodeStubAssembler::ChangeUintPtrToTagged(
                &raw mut (*this).base.base,
                TypedCodeAssemblerVariable::<UintPtrT>::value(length),
            )),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, detached);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(CodeStubAssembler::ChangeUintPtrToTagged(
                &raw mut (*this).base.base,
                CodeAssembler::UintPtrConstant(&raw mut (*this).base.base.base_CodeAssembler, 0),
            )),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_TypedArrayPrototypeLength_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        // https://tc39.es/ecma262/#sec-get-%typedarray%.prototype.length
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Builtin_TypedArrayPrototypeLength_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        // https://tc39.es/ecma262/#sec-get-%typedarray%.prototype.length
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        TypedArrayBuiltinsAssembler::ctor(this as *mut TypedArrayBuiltinsAssembler, state);
        // https://tc39.es/ecma262/#sec-get-%typedarray%.prototype.length
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TypedArrayBuiltinsAssembler::dtor(this as *mut TypedArrayBuiltinsAssembler); }
}

impl TypedArrayBuiltinsAssembler {
    /// Returns true if kind is either UINT8_ELEMENTS, UINT8_CLAMPED_ELEMENTS,
    /// RAB_GSAB_UINT8_ELEMENTS, or RAB_GSAB_UINT8_CLAMPED_ELEMENTS.
    pub unsafe fn IsUint8ElementsKind(this: *mut Self, kind: TNode<Int32T>) -> TNode<BoolT> {
        CodeAssembler::Word32Or(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::Word32Or(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler::Word32Equal_TNode_Word32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<Word32T>::new_T::<Int32T>(kind),
                    TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                        &raw mut (*this).base.base_CodeAssembler,
                        UINT8_ELEMENTS as i32,
                    )),
                ),
                CodeAssembler::Word32Equal_TNode_Word32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<Word32T>::new_T::<Int32T>(kind),
                    TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                        &raw mut (*this).base.base_CodeAssembler,
                        UINT8_CLAMPED_ELEMENTS as i32,
                    )),
                ),
            ),
            CodeAssembler::Word32Or(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler::Word32Equal_TNode_Word32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<Word32T>::new_T::<Int32T>(kind),
                    TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                        &raw mut (*this).base.base_CodeAssembler,
                        RAB_GSAB_UINT8_ELEMENTS as i32,
                    )),
                ),
                CodeAssembler::Word32Equal_TNode_Word32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<Word32T>::new_T::<Int32T>(kind),
                    TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                        &raw mut (*this).base.base_CodeAssembler,
                        RAB_GSAB_UINT8_CLAMPED_ELEMENTS as i32,
                    )),
                ),
            ),
        )
    }

    /// Returns true if kind is either BIGINT64_ELEMENTS, BIGUINT64_ELEMENTS,
    /// RAB_GSAB_BIGINT64_ELEMENTS, or RAB_GSAB_BIGUINT64_ELEMENTS.
    pub unsafe fn IsBigInt64ElementsKind(this: *mut Self, kind: TNode<Int32T>) -> TNode<BoolT> {
        const { assert!(BIGUINT64_ELEMENTS as i32 + 1 == BIGINT64_ELEMENTS as i32) };
        CodeAssembler::Word32Or(
            &raw mut (*this).base.base_CodeAssembler,
            CodeStubAssembler::IsElementsKindInRange(
                this as *mut CodeStubAssembler,
                kind,
                BIGUINT64_ELEMENTS,
                BIGINT64_ELEMENTS,
            ),
            CodeStubAssembler::IsElementsKindInRange(
                this as *mut CodeStubAssembler,
                kind,
                RAB_GSAB_BIGUINT64_ELEMENTS,
                RAB_GSAB_BIGINT64_ELEMENTS,
            ),
        )
    }

    /// Returns the byte size of an element for a TypedArray elements kind.
    pub unsafe fn GetTypedArrayElementSize(this: *mut Self, elements_kind: TNode<Int32T>) -> TNode<IntPtrT> {
        rt::local!(element_size, TypedCodeAssemblerVariable<IntPtrT>);
        TypedCodeAssemblerVariable::<IntPtrT>::ctor::<{ PhiMachineRepresentationOf_IntPtrT }>(
            element_size,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _element_size = rt::guard(element_size);
        {
            rt::temp!(t_1, __Cr_function_c4f7d<ElementsKind, i32>);
            Self::DispatchTypedArrayByElementsKind(this, TNode::<Word32T>::new_T::<Int32T>(elements_kind), {
                <__Cr_function_c4f7d<ElementsKind, i32>>::__Cr_ctor_Lambda_void_Lambda_647_f0d15(
                    t_1.p(),
                    TypedArrayBuiltinsAssembler_GetTypedArrayElementSize_Lambda { element_size, this_: this },
                );
                t_1.live()
            });
        }
        TypedCodeAssemblerVariable::<IntPtrT>::value(element_size)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedArrayBuiltinsAssembler_GetTypedArrayElementSize_Lambda {
    pub element_size: *mut TypedCodeAssemblerVariable<IntPtrT>,
    pub this_: *mut TypedArrayBuiltinsAssembler,
}

impl TypedArrayBuiltinsAssembler_GetTypedArrayElementSize_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, el_kind: ElementsKind, size: i32, typed_array_fun_index: i32) {
        TypedCodeAssemblerVariable::<IntPtrT>::op_assign(
            (*this).element_size,
            CodeAssembler::IntPtrConstant(&raw mut (*(*this).this_).base.base_CodeAssembler, size as isize),
        );
    }
}

impl TypedArrayBuiltinsAssembler {
    /// Returns information (byte size and map) about a TypedArray's elements.
    pub unsafe fn GetTypedArrayElementsInfo_TNode_JSTypedArray(
        this: *mut Self,
        typed_array: TNode<JSTypedArray>,
    ) -> TorqueStructTypedArrayElementsInfo {
        Self::GetTypedArrayElementsInfo(
            this,
            CodeStubAssembler::LoadMap(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::new_T::<JSTypedArray>(typed_array),
            ),
        )
    }

    pub unsafe fn GetTypedArrayElementsInfo(this: *mut Self, map: TNode<Map>) -> TorqueStructTypedArrayElementsInfo {
        let elements_kind = CodeStubAssembler::LoadMapElementsKind(this as *mut CodeStubAssembler, map);
        rt::local!(var_size_log2, TypedCodeAssemblerVariable<UintPtrT>);
        TypedCodeAssemblerVariable::<UintPtrT>::ctor::<{ PhiMachineRepresentationOf_UintPtrT }>(
            var_size_log2,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_size_log2 = rt::guard(var_size_log2);
        rt::local!(var_map, TypedCodeAssemblerVariable<Map>);
        TypedCodeAssemblerVariable::<Map>::ctor::<{ PhiMachineRepresentationOf_Map }>(
            var_map,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_map = rt::guard(var_map);
        ReadOnlyRoots::new_Isolate_ptr(CodeAssembler::isolate(&raw const (*this).base.base_CodeAssembler));
        {
            rt::temp!(t_1, __Cr_function_c4f7d<ElementsKind, i32>);
            Self::DispatchTypedArrayByElementsKind(this, TNode::<Word32T>::new_T::<Int32T>(elements_kind), {
                <__Cr_function_c4f7d<ElementsKind, i32>>::__Cr_ctor_Lambda_void_Lambda_647_543a6(
                    t_1.p(),
                    TypedArrayBuiltinsAssembler_GetTypedArrayElementsInfo_Lambda { var_size_log2, this_: this },
                );
                t_1.live()
            });
        }
        TorqueStructTypedArrayElementsInfo {
            sizeLog2: TypedCodeAssemblerVariable::<UintPtrT>::value(var_size_log2),
            kind: elements_kind,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedArrayBuiltinsAssembler_GetTypedArrayElementsInfo_Lambda {
    pub var_size_log2: *mut TypedCodeAssemblerVariable<UintPtrT>,
    pub this_: *mut TypedArrayBuiltinsAssembler,
}

impl TypedArrayBuiltinsAssembler_GetTypedArrayElementsInfo_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, kind: ElementsKind, size: i32, typed_array_fun_index: i32) {
        TypedCodeAssemblerVariable::<UintPtrT>::op_assign(
            (*this).var_size_log2,
            CodeAssembler::UintPtrConstant(
                &raw mut (*(*this).this_).base.base_CodeAssembler,
                ElementsKindToShiftSize(kind) as usize,
            ),
        );
    }
}

impl TypedArrayBuiltinsAssembler {
    pub unsafe fn GetDefaultConstructor(
        this: *mut Self,
        context: TNode<Context>,
        exemplar: TNode<JSTypedArray>,
    ) -> TNode<JSFunction> {
        rt::local!(context_slot, TypedCodeAssemblerVariable<IntPtrT>);
        TypedCodeAssemblerVariable::<IntPtrT>::ctor::<{ PhiMachineRepresentationOf_IntPtrT }>(
            context_slot,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _context_slot = rt::guard(context_slot);
        let elements_kind = CodeStubAssembler::LoadElementsKind(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::new_T::<JSTypedArray>(exemplar),
        );
        {
            rt::temp!(t_1, __Cr_function_c4f7d<ElementsKind, i32>);
            Self::DispatchTypedArrayByElementsKind(this, TNode::<Word32T>::new_T::<Int32T>(elements_kind), {
                <__Cr_function_c4f7d<ElementsKind, i32>>::__Cr_ctor_Lambda_void_Lambda_647_df7fa(
                    t_1.p(),
                    TypedArrayBuiltinsAssembler_GetDefaultConstructor_Lambda { context_slot, this_: this },
                );
                t_1.live()
            });
        }
        <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSFunction(&mut CodeAssembler::Cast_T::<Object>(
            &raw mut (*this).base.base_CodeAssembler,
            TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_TNode_IntPtrT(
                &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                TNode::<Context>::new_T::<NativeContext>(CodeStubAssembler::LoadNativeContext(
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
pub struct TypedArrayBuiltinsAssembler_GetDefaultConstructor_Lambda {
    pub context_slot: *mut TypedCodeAssemblerVariable<IntPtrT>,
    pub this_: *mut TypedArrayBuiltinsAssembler,
}

impl TypedArrayBuiltinsAssembler_GetDefaultConstructor_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, el_kind: ElementsKind, size: i32, typed_array_function_index: i32) {
        TypedCodeAssemblerVariable::<IntPtrT>::op_assign(
            (*this).context_slot,
            CodeAssembler::IntPtrConstant(
                &raw mut (*(*this).this_).base.base_CodeAssembler,
                typed_array_function_index as isize,
            ),
        );
    }
}

impl TypedArrayBuiltinsAssembler {
    /// Implements `ValidateTypedArray` except the
    /// `IsTypedArrayOutOfBounds(taRecord)` check. Useful if later code already
    /// does that validation. https://tc39.es/ecma262/#sec-validatetypedarray
    pub unsafe fn PartiallyValidateTypedArrayMaybeOOB(
        this: *mut Self,
        context: TNode<Context>,
        obj: TNode<Object>,
        method_name: *const i8,
        access_mode: TypedArrayAccessMode,
    ) -> TNode<JSTypedArray> {
        rt::local!(success, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(success, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _success = rt::guard(success);
        rt::local!(fail, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(fail, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _fail = rt::guard(fail);
        // If it is not a typed array, throw
        CodeStubAssembler::ThrowIfNotJSTypedArray(this as *mut CodeStubAssembler, context, obj, fail, method_name);
        // If the typed array's buffer is detached or immutable, throw
        let buffer = CodeStubAssembler::LoadJSArrayBufferViewBuffer(
            this as *mut CodeStubAssembler,
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSArrayBufferView(
                &mut CodeAssembler::Cast_T::<Object>(&raw mut (*this).base.base_CodeAssembler, obj, rt::EMPTY.as_ptr()),
            ),
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(TorqueGeneratedExportedMacrosAssembler::IsDetachedBuffer(
                &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                buffer,
            )),
            fail,
            goto_hint::kNone,
        );
        if access_mode == typed_array_access_mode::kWrite {
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(TorqueGeneratedExportedMacrosAssembler::IsImmutableArrayBuffer(
                    &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                    buffer,
                )),
                fail,
                goto_hint::kNone,
            );
        }
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, success);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, fail);
        if access_mode == typed_array_access_mode::kWrite {
            CodeStubAssembler::ThrowTypeError(
                this as *mut CodeStubAssembler,
                context,
                message_template::kTypedArrayValidateWriteErrorOperation,
                method_name,
                std::ptr::null::<i8>(),
            );
        } else {
            CodeStubAssembler::ThrowTypeError(
                this as *mut CodeStubAssembler,
                context,
                message_template::kTypedArrayValidateErrorOperation,
                method_name,
                std::ptr::null::<i8>(),
            );
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, success);
        // Does not check for OOB since the clients of this function do that already.

        <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSTypedArray(&mut CodeAssembler::Cast_T::<Object>(
            &raw mut (*this).base.base_CodeAssembler,
            obj,
            rt::EMPTY.as_ptr(),
        ))
    }

    /// Implements `ValidateTypedArray` and also returns the length.
    /// https://tc39.es/ecma262/#sec-validatetypedarray
    pub unsafe fn ValidateTypedArrayAndGetLength(
        this: *mut Self,
        context: TNode<Context>,
        obj: TNode<Object>,
        method_name: *const i8,
        access_mode: TypedArrayAccessMode,
    ) -> TNode<UintPtrT> {
        rt::local!(success, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(success, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _success = rt::guard(success);
        rt::local!(fail, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(fail, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _fail = rt::guard(fail);
        // If it is not a typed array, throw
        CodeStubAssembler::ThrowIfNotJSTypedArray(this as *mut CodeStubAssembler, context, obj, fail, method_name);
        let length = CodeStubAssembler::LoadJSTypedArrayLengthAndValidate(
            this as *mut CodeStubAssembler,
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSTypedArray(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base_CodeAssembler,
                obj,
                rt::EMPTY.as_ptr(),
            )),
            access_mode,
            fail,
            __Cr_optional_15d95::<TNode<Int32T>>::__Cr_new_nullopt_t_7c9c5(nullopt),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, success);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, fail);
        if access_mode == typed_array_access_mode::kWrite {
            CodeStubAssembler::ThrowTypeError(
                this as *mut CodeStubAssembler,
                context,
                message_template::kTypedArrayValidateWriteErrorOperation,
                method_name,
                std::ptr::null::<i8>(),
            );
        } else {
            CodeStubAssembler::ThrowTypeError(
                this as *mut CodeStubAssembler,
                context,
                message_template::kTypedArrayValidateErrorOperation,
                method_name,
                std::ptr::null::<i8>(),
            );
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, success);
        length
    }

    pub unsafe fn CallCMemmove(
        this: *mut Self,
        dest_ptr: TNode<RawPtrT>,
        src_ptr: TNode<RawPtrT>,
        byte_length: TNode<UintPtrT>,
    ) {
        let memmove = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::libc_memmove_function(),
        );
        CodeAssembler::CallCFunction_Node_ptr_optional_MachineType_T_T_T_1647::<RawPtrT, RawPtrT, UintPtrT>(
            &raw mut (*this).base.base_CodeAssembler,
            memmove.to_Node_ptr(),
            __Cr_optional_15d95::<MachineType>::__Cr_new_T_389_124fd(MachineType::AnyTagged()),
            __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<RawPtrT>>(MachineType::Pointer(), dest_ptr),
            __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<RawPtrT>>(MachineType::Pointer(), src_ptr),
            __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<UintPtrT>>(MachineType::UintPtr(), byte_length),
        );
    }

    pub unsafe fn CallCRelaxedMemmove(
        this: *mut Self,
        dest_ptr: TNode<RawPtrT>,
        src_ptr: TNode<RawPtrT>,
        byte_length: TNode<UintPtrT>,
    ) {
        let memmove = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::relaxed_memmove_function(),
        );
        CodeAssembler::CallCFunction_Node_ptr_optional_MachineType_T_T_T_1647::<RawPtrT, RawPtrT, UintPtrT>(
            &raw mut (*this).base.base_CodeAssembler,
            memmove.to_Node_ptr(),
            __Cr_optional_15d95::<MachineType>::__Cr_new_T_389_124fd(MachineType::AnyTagged()),
            __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<RawPtrT>>(MachineType::Pointer(), dest_ptr),
            __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<RawPtrT>>(MachineType::Pointer(), src_ptr),
            __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<UintPtrT>>(MachineType::UintPtr(), byte_length),
        );
    }

    pub unsafe fn CallCMemcpy(
        this: *mut Self,
        dest_ptr: TNode<RawPtrT>,
        src_ptr: TNode<RawPtrT>,
        byte_length: TNode<UintPtrT>,
    ) {
        let memcpy = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::libc_memcpy_function(),
        );
        CodeAssembler::CallCFunction_Node_ptr_optional_MachineType_T_T_T_1647::<RawPtrT, RawPtrT, UintPtrT>(
            &raw mut (*this).base.base_CodeAssembler,
            memcpy.to_Node_ptr(),
            __Cr_optional_15d95::<MachineType>::__Cr_new_T_389_124fd(MachineType::AnyTagged()),
            __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<RawPtrT>>(MachineType::Pointer(), dest_ptr),
            __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<RawPtrT>>(MachineType::Pointer(), src_ptr),
            __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<UintPtrT>>(MachineType::UintPtr(), byte_length),
        );
    }

    pub unsafe fn CallCRelaxedMemcpy(
        this: *mut Self,
        dest_ptr: TNode<RawPtrT>,
        src_ptr: TNode<RawPtrT>,
        byte_length: TNode<UintPtrT>,
    ) {
        let relaxed_memcpy = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::relaxed_memcpy_function(),
        );
        CodeAssembler::CallCFunction_Node_ptr_optional_MachineType_T_T_T_1647::<RawPtrT, RawPtrT, UintPtrT>(
            &raw mut (*this).base.base_CodeAssembler,
            relaxed_memcpy.to_Node_ptr(),
            __Cr_optional_15d95::<MachineType>::__Cr_new_T_389_124fd(MachineType::AnyTagged()),
            __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<RawPtrT>>(MachineType::Pointer(), dest_ptr),
            __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<RawPtrT>>(MachineType::Pointer(), src_ptr),
            __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<UintPtrT>>(MachineType::UintPtr(), byte_length),
        );
    }

    pub unsafe fn CallCMemset(
        this: *mut Self,
        dest_ptr: TNode<RawPtrT>,
        value: TNode<IntPtrT>,
        length: TNode<UintPtrT>,
    ) {
        let memset = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::libc_memset_function(),
        );
        CodeAssembler::CallCFunction_Node_ptr_optional_MachineType_T_T_T_1647::<RawPtrT, IntPtrT, UintPtrT>(
            &raw mut (*this).base.base_CodeAssembler,
            memset.to_Node_ptr(),
            __Cr_optional_15d95::<MachineType>::__Cr_new_T_389_124fd(MachineType::AnyTagged()),
            __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<RawPtrT>>(MachineType::Pointer(), dest_ptr),
            __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<IntPtrT>>(MachineType::IntPtr(), value),
            __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<UintPtrT>>(MachineType::UintPtr(), length),
        );
    }

    pub unsafe fn CallCCopyFastNumberJSArrayElementsToTypedArray(
        this: *mut Self,
        context: TNode<Context>,
        source: TNode<JSArray>,
        dest: TNode<JSTypedArray>,
        source_length: TNode<UintPtrT>,
        offset: TNode<UintPtrT>,
    ) {
        let f = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::copy_fast_number_jsarray_elements_to_typed_array(),
        );
        CodeAssembler::CallCFunction_Node_ptr_optional_MachineType_T_T_T_T_T_1647::<
            Context,
            JSArray,
            JSTypedArray,
            UintPtrT,
            UintPtrT,
        >(
            &raw mut (*this).base.base_CodeAssembler,
            f.to_Node_ptr(),
            __Cr_optional_15d95::<MachineType>::__Cr_new_T_389_124fd(MachineType::AnyTagged()),
            __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<Context>>(MachineType::AnyTagged(), context),
            __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<JSArray>>(MachineType::AnyTagged(), source),
            __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<JSTypedArray>>(MachineType::AnyTagged(), dest),
            __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<UintPtrT>>(MachineType::UintPtr(), source_length),
            __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<UintPtrT>>(MachineType::UintPtr(), offset),
        );
    }

    pub unsafe fn CallCCopyTypedArrayElementsToTypedArray(
        this: *mut Self,
        source: TNode<JSTypedArray>,
        dest: TNode<JSTypedArray>,
        source_length: TNode<UintPtrT>,
        offset: TNode<UintPtrT>,
    ) {
        let f = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::copy_typed_array_elements_to_typed_array(),
        );
        CodeAssembler::CallCFunction_Node_ptr_optional_MachineType_T_T_T_T_1647::<
            JSTypedArray,
            JSTypedArray,
            UintPtrT,
            UintPtrT,
        >(
            &raw mut (*this).base.base_CodeAssembler,
            f.to_Node_ptr(),
            __Cr_optional_15d95::<MachineType>::__Cr_new_T_389_124fd(MachineType::AnyTagged()),
            __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<JSTypedArray>>(MachineType::AnyTagged(), source),
            __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<JSTypedArray>>(MachineType::AnyTagged(), dest),
            __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<UintPtrT>>(MachineType::UintPtr(), source_length),
            __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<UintPtrT>>(MachineType::UintPtr(), offset),
        );
    }

    pub unsafe fn CallCCopyTypedArrayElementsSlice(
        this: *mut Self,
        source: TNode<JSTypedArray>,
        dest: TNode<JSTypedArray>,
        start: TNode<UintPtrT>,
        end: TNode<UintPtrT>,
    ) {
        let f = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::copy_typed_array_elements_slice(),
        );
        CodeAssembler::CallCFunction_Node_ptr_optional_MachineType_T_T_T_T_1647::<
            JSTypedArray,
            JSTypedArray,
            UintPtrT,
            UintPtrT,
        >(
            &raw mut (*this).base.base_CodeAssembler,
            f.to_Node_ptr(),
            __Cr_optional_15d95::<MachineType>::__Cr_new_T_389_124fd(MachineType::AnyTagged()),
            __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<JSTypedArray>>(MachineType::AnyTagged(), source),
            __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<JSTypedArray>>(MachineType::AnyTagged(), dest),
            __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<UintPtrT>>(MachineType::UintPtr(), start),
            __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<UintPtrT>>(MachineType::UintPtr(), end),
        );
    }

    pub unsafe fn DispatchTypedArrayByElementsKind(
        this: *mut Self,
        elements_kind: TNode<Word32T>,
        case_function: *const __Cr_function_c4f7d<ElementsKind, i32>,
    ) {
        rt::local!(next, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(next, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _next = rt::guard(next);
        rt::local!(if_unknown_type, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_unknown_type,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _if_unknown_type = rt::guard(if_unknown_type);
        let mut elements_kinds: [i32; 24] = [
            UINT8_ELEMENTS as i32,
            INT8_ELEMENTS as i32,
            UINT16_ELEMENTS as i32,
            INT16_ELEMENTS as i32,
            UINT32_ELEMENTS as i32,
            INT32_ELEMENTS as i32,
            BIGUINT64_ELEMENTS as i32,
            BIGINT64_ELEMENTS as i32,
            UINT8_CLAMPED_ELEMENTS as i32,
            FLOAT32_ELEMENTS as i32,
            FLOAT64_ELEMENTS as i32,
            FLOAT16_ELEMENTS as i32,
            RAB_GSAB_UINT8_ELEMENTS as i32,
            RAB_GSAB_INT8_ELEMENTS as i32,
            RAB_GSAB_UINT16_ELEMENTS as i32,
            RAB_GSAB_INT16_ELEMENTS as i32,
            RAB_GSAB_UINT32_ELEMENTS as i32,
            RAB_GSAB_INT32_ELEMENTS as i32,
            RAB_GSAB_BIGUINT64_ELEMENTS as i32,
            RAB_GSAB_BIGINT64_ELEMENTS as i32,
            RAB_GSAB_UINT8_CLAMPED_ELEMENTS as i32,
            RAB_GSAB_FLOAT32_ELEMENTS as i32,
            RAB_GSAB_FLOAT64_ELEMENTS as i32,
            RAB_GSAB_FLOAT16_ELEMENTS as i32,
        ];
        rt::local!(if_uint8array, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_uint8array,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_uint8array = rt::guard(if_uint8array);
        rt::local!(if_int8array, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_int8array,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_int8array = rt::guard(if_int8array);
        rt::local!(if_uint16array, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_uint16array,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_uint16array = rt::guard(if_uint16array);
        rt::local!(if_int16array, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_int16array,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_int16array = rt::guard(if_int16array);
        rt::local!(if_uint32array, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_uint32array,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_uint32array = rt::guard(if_uint32array);
        rt::local!(if_int32array, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_int32array,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_int32array = rt::guard(if_int32array);
        rt::local!(if_biguint64array, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_biguint64array,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_biguint64array = rt::guard(if_biguint64array);
        rt::local!(if_bigint64array, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_bigint64array,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_bigint64array = rt::guard(if_bigint64array);
        rt::local!(if_uint8_clampedarray, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_uint8_clampedarray,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_uint8_clampedarray = rt::guard(if_uint8_clampedarray);
        rt::local!(if_float32array, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_float32array,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_float32array = rt::guard(if_float32array);
        rt::local!(if_float64array, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_float64array,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_float64array = rt::guard(if_float64array);
        rt::local!(if_float16array, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_float16array,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_float16array = rt::guard(if_float16array);
        rt::local!(if_rab_gsab_uint8array, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_rab_gsab_uint8array,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_rab_gsab_uint8array = rt::guard(if_rab_gsab_uint8array);
        rt::local!(if_rab_gsab_int8array, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_rab_gsab_int8array,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_rab_gsab_int8array = rt::guard(if_rab_gsab_int8array);
        rt::local!(if_rab_gsab_uint16array, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_rab_gsab_uint16array,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_rab_gsab_uint16array = rt::guard(if_rab_gsab_uint16array);
        rt::local!(if_rab_gsab_int16array, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_rab_gsab_int16array,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_rab_gsab_int16array = rt::guard(if_rab_gsab_int16array);
        rt::local!(if_rab_gsab_uint32array, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_rab_gsab_uint32array,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_rab_gsab_uint32array = rt::guard(if_rab_gsab_uint32array);
        rt::local!(if_rab_gsab_int32array, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_rab_gsab_int32array,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_rab_gsab_int32array = rt::guard(if_rab_gsab_int32array);
        rt::local!(if_rab_gsab_biguint64array, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_rab_gsab_biguint64array,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_rab_gsab_biguint64array = rt::guard(if_rab_gsab_biguint64array);
        rt::local!(if_rab_gsab_bigint64array, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_rab_gsab_bigint64array,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_rab_gsab_bigint64array = rt::guard(if_rab_gsab_bigint64array);
        rt::local!(if_rab_gsab_uint8_clampedarray, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_rab_gsab_uint8_clampedarray,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_rab_gsab_uint8_clampedarray = rt::guard(if_rab_gsab_uint8_clampedarray);
        rt::local!(if_rab_gsab_float32array, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_rab_gsab_float32array,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_rab_gsab_float32array = rt::guard(if_rab_gsab_float32array);
        rt::local!(if_rab_gsab_float64array, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_rab_gsab_float64array,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_rab_gsab_float64array = rt::guard(if_rab_gsab_float64array);
        rt::local!(if_rab_gsab_float16array, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_rab_gsab_float16array,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_rab_gsab_float16array = rt::guard(if_rab_gsab_float16array);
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
        CodeAssembler::Switch(
            &raw mut (*this).base.base_CodeAssembler,
            elements_kind.to_Node_ptr(),
            if_unknown_type,
            &raw mut elements_kinds as *const i32,
            &raw mut elements_kind_labels as *mut *mut CodeAssemblerLabel,
            rt::len(&raw const elements_kinds),
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_uint8array);
        <__Cr_function_c4f7d<ElementsKind, i32>>::__Cr_call_T_T_T_const_53249(
            case_function,
            UINT8_ELEMENTS,
            size_of::<u8>() as i32,
            Context::UINT8_ARRAY_FUN_INDEX as i32,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_int8array);
        <__Cr_function_c4f7d<ElementsKind, i32>>::__Cr_call_T_T_T_const_53249(
            case_function,
            INT8_ELEMENTS,
            size_of::<i8>() as i32,
            Context::INT8_ARRAY_FUN_INDEX as i32,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_uint16array);
        <__Cr_function_c4f7d<ElementsKind, i32>>::__Cr_call_T_T_T_const_53249(
            case_function,
            UINT16_ELEMENTS,
            size_of::<u16>() as i32,
            Context::UINT16_ARRAY_FUN_INDEX as i32,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_int16array);
        <__Cr_function_c4f7d<ElementsKind, i32>>::__Cr_call_T_T_T_const_53249(
            case_function,
            INT16_ELEMENTS,
            size_of::<i16>() as i32,
            Context::INT16_ARRAY_FUN_INDEX as i32,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_uint32array);
        <__Cr_function_c4f7d<ElementsKind, i32>>::__Cr_call_T_T_T_const_53249(
            case_function,
            UINT32_ELEMENTS,
            size_of::<u32>() as i32,
            Context::UINT32_ARRAY_FUN_INDEX as i32,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_int32array);
        <__Cr_function_c4f7d<ElementsKind, i32>>::__Cr_call_T_T_T_const_53249(
            case_function,
            INT32_ELEMENTS,
            size_of::<i32>() as i32,
            Context::INT32_ARRAY_FUN_INDEX as i32,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_biguint64array);
        <__Cr_function_c4f7d<ElementsKind, i32>>::__Cr_call_T_T_T_const_53249(
            case_function,
            BIGUINT64_ELEMENTS,
            size_of::<usize>() as i32,
            Context::BIGUINT64_ARRAY_FUN_INDEX as i32,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_bigint64array);
        <__Cr_function_c4f7d<ElementsKind, i32>>::__Cr_call_T_T_T_const_53249(
            case_function,
            BIGINT64_ELEMENTS,
            size_of::<isize>() as i32,
            Context::BIGINT64_ARRAY_FUN_INDEX as i32,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_uint8_clampedarray);
        <__Cr_function_c4f7d<ElementsKind, i32>>::__Cr_call_T_T_T_const_53249(
            case_function,
            UINT8_CLAMPED_ELEMENTS,
            size_of::<u8>() as i32,
            Context::UINT8_CLAMPED_ARRAY_FUN_INDEX as i32,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_float32array);
        <__Cr_function_c4f7d<ElementsKind, i32>>::__Cr_call_T_T_T_const_53249(
            case_function,
            FLOAT32_ELEMENTS,
            size_of::<f32>() as i32,
            Context::FLOAT32_ARRAY_FUN_INDEX as i32,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_float64array);
        <__Cr_function_c4f7d<ElementsKind, i32>>::__Cr_call_T_T_T_const_53249(
            case_function,
            FLOAT64_ELEMENTS,
            size_of::<f64>() as i32,
            Context::FLOAT64_ARRAY_FUN_INDEX as i32,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_float16array);
        <__Cr_function_c4f7d<ElementsKind, i32>>::__Cr_call_T_T_T_const_53249(
            case_function,
            FLOAT16_ELEMENTS,
            size_of::<u16>() as i32,
            Context::FLOAT16_ARRAY_FUN_INDEX as i32,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_rab_gsab_uint8array);
        <__Cr_function_c4f7d<ElementsKind, i32>>::__Cr_call_T_T_T_const_53249(
            case_function,
            RAB_GSAB_UINT8_ELEMENTS,
            size_of::<u8>() as i32,
            Context::UINT8_ARRAY_FUN_INDEX as i32,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_rab_gsab_int8array);
        <__Cr_function_c4f7d<ElementsKind, i32>>::__Cr_call_T_T_T_const_53249(
            case_function,
            RAB_GSAB_INT8_ELEMENTS,
            size_of::<i8>() as i32,
            Context::INT8_ARRAY_FUN_INDEX as i32,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_rab_gsab_uint16array);
        <__Cr_function_c4f7d<ElementsKind, i32>>::__Cr_call_T_T_T_const_53249(
            case_function,
            RAB_GSAB_UINT16_ELEMENTS,
            size_of::<u16>() as i32,
            Context::UINT16_ARRAY_FUN_INDEX as i32,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_rab_gsab_int16array);
        <__Cr_function_c4f7d<ElementsKind, i32>>::__Cr_call_T_T_T_const_53249(
            case_function,
            RAB_GSAB_INT16_ELEMENTS,
            size_of::<i16>() as i32,
            Context::INT16_ARRAY_FUN_INDEX as i32,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_rab_gsab_uint32array);
        <__Cr_function_c4f7d<ElementsKind, i32>>::__Cr_call_T_T_T_const_53249(
            case_function,
            RAB_GSAB_UINT32_ELEMENTS,
            size_of::<u32>() as i32,
            Context::UINT32_ARRAY_FUN_INDEX as i32,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_rab_gsab_int32array);
        <__Cr_function_c4f7d<ElementsKind, i32>>::__Cr_call_T_T_T_const_53249(
            case_function,
            RAB_GSAB_INT32_ELEMENTS,
            size_of::<i32>() as i32,
            Context::INT32_ARRAY_FUN_INDEX as i32,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_rab_gsab_biguint64array);
        <__Cr_function_c4f7d<ElementsKind, i32>>::__Cr_call_T_T_T_const_53249(
            case_function,
            RAB_GSAB_BIGUINT64_ELEMENTS,
            size_of::<usize>() as i32,
            Context::BIGUINT64_ARRAY_FUN_INDEX as i32,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_rab_gsab_bigint64array);
        <__Cr_function_c4f7d<ElementsKind, i32>>::__Cr_call_T_T_T_const_53249(
            case_function,
            RAB_GSAB_BIGINT64_ELEMENTS,
            size_of::<isize>() as i32,
            Context::BIGINT64_ARRAY_FUN_INDEX as i32,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_rab_gsab_uint8_clampedarray);
        <__Cr_function_c4f7d<ElementsKind, i32>>::__Cr_call_T_T_T_const_53249(
            case_function,
            RAB_GSAB_UINT8_CLAMPED_ELEMENTS,
            size_of::<u8>() as i32,
            Context::UINT8_CLAMPED_ARRAY_FUN_INDEX as i32,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_rab_gsab_float32array);
        <__Cr_function_c4f7d<ElementsKind, i32>>::__Cr_call_T_T_T_const_53249(
            case_function,
            RAB_GSAB_FLOAT32_ELEMENTS,
            size_of::<f32>() as i32,
            Context::FLOAT32_ARRAY_FUN_INDEX as i32,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_rab_gsab_float64array);
        <__Cr_function_c4f7d<ElementsKind, i32>>::__Cr_call_T_T_T_const_53249(
            case_function,
            RAB_GSAB_FLOAT64_ELEMENTS,
            size_of::<f64>() as i32,
            Context::FLOAT64_ARRAY_FUN_INDEX as i32,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_rab_gsab_float16array);
        <__Cr_function_c4f7d<ElementsKind, i32>>::__Cr_call_T_T_T_const_53249(
            case_function,
            RAB_GSAB_FLOAT16_ELEMENTS,
            size_of::<u16>() as i32,
            Context::FLOAT16_ARRAY_FUN_INDEX as i32,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_unknown_type);
        CodeAssembler::Unreachable(&raw mut (*this).base.base_CodeAssembler);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, next);
    }

    pub unsafe fn SetJSTypedArrayOnHeapDataPtr(
        this: *mut Self,
        holder: TNode<JSTypedArray>,
        base: TNode<ByteArray>,
        mut offset: TNode<UintPtrT>,
    ) {
        offset = CodeAssembler::UintPtrAdd(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::UintPtrConstant(
                &raw mut (*this).base.base_CodeAssembler,
                ByteArray::OffsetOfDataStart_ByteArray().wrapping_sub(kHeapObjectTag) as usize,
            ),
            offset,
        );
        let full_base = CodeAssembler::Signed(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::BitcastTaggedToWord(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<Object>::new_T::<ByteArray>(base),
            )),
        );
        let compressed_base = CodeStubAssembler::TruncateIntPtrToInt32(this as *mut CodeStubAssembler, full_base);
        // TODO(v8:9706): Add a way to directly use kRootRegister value.
        let ptr_compr_cage_base = CodeAssembler::IntPtrSub_TNode_IntPtrT(
            &raw mut (*this).base.base_CodeAssembler,
            full_base,
            CodeAssembler::Signed(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<WordT>::new_T::<UintPtrT>(CodeAssembler::ChangeUint32ToWord(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<Word32T>::new_T::<Int32T>(compressed_base),
                )),
            ),
        );
        // Add JSTypedArray::ExternalPointerCompensationForOnHeapArray() to offset.
        // See JSTypedArray::InitOnHeapDataPtrAfterDeserialization().
        offset = CodeAssembler::Unsigned(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::IntPtrAdd(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<WordT>::new_T::<UintPtrT>(offset),
                TNode::<WordT>::new_T::<IntPtrT>(ptr_compr_cage_base),
            ),
        );
        TorqueGeneratedExportedMacrosAssembler::StoreJSTypedArrayBasePointer(
            &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
            holder,
            TNode_Union_ByteArray_Smi::new_T::<ByteArray>(base),
        );
        CodeStubAssembler::StoreJSTypedArrayExternalPointerPtr(
            this as *mut CodeStubAssembler,
            holder,
            CodeAssembler::ReinterpretCast::<RawPtrT>(&raw mut (*this).base.base_CodeAssembler, offset.to_Node_ptr()),
        );
    }

    pub unsafe fn SetJSTypedArrayOffHeapDataPtr(
        this: *mut Self,
        holder: TNode<JSTypedArray>,
        mut base: TNode<RawPtrT>,
        offset: TNode<UintPtrT>,
    ) {
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier::<
            Smi,
            { internal_MachineRepresentationOf_01265::<Smi>::value },
        >(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::new_T::<JSTypedArray>(holder),
            offset_of!(JSTypedArray, base_pointer_) as i32,
            CodeAssembler::SmiConstant(&raw mut (*this).base.base_CodeAssembler, 0),
        );
        base = CodeAssembler::RawPtrAdd(
            &raw mut (*this).base.base_CodeAssembler,
            base,
            CodeAssembler::Signed(&raw mut (*this).base.base_CodeAssembler, TNode::<WordT>::new_T::<UintPtrT>(offset)),
        );
        CodeStubAssembler::StoreJSTypedArrayExternalPointerPtr(this as *mut CodeStubAssembler, holder, base);
    }

    pub unsafe fn StoreJSTypedArrayElementFromNumeric(
        this: *mut Self,
        context: TNode<Context>,
        typed_array: TNode<JSTypedArray>,
        index: TNode<UintPtrT>,
        value: TNode<Numeric>,
        elements_kind: ElementsKind,
    ) {
        let data_ptr = CodeStubAssembler::LoadJSTypedArrayDataPtr(this as *mut CodeStubAssembler, typed_array);
        match elements_kind {
            UINT8_ELEMENTS | UINT8_CLAMPED_ELEMENTS | INT8_ELEMENTS | UINT16_ELEMENTS | INT16_ELEMENTS => {
                CodeStubAssembler::StoreElement::<UintPtrT, Int32T>(
                    this as *mut CodeStubAssembler,
                    data_ptr,
                    elements_kind,
                    index,
                    CodeStubAssembler::SmiToInt32(
                        this as *mut CodeStubAssembler,
                        <CodeAssembler_CheckedNode<Numeric, true>>::to_TNode_Smi(
                            &mut CodeAssembler::Cast_T::<Numeric>(
                                &raw mut (*this).base.base_CodeAssembler,
                                value,
                                rt::EMPTY.as_ptr(),
                            ),
                        ),
                    ),
                );
            }
            UINT32_ELEMENTS | INT32_ELEMENTS => {
                CodeStubAssembler::StoreElement_UintPtrT_Word32T(
                    this as *mut CodeStubAssembler,
                    data_ptr,
                    elements_kind,
                    index,
                    CodeStubAssembler::TruncateTaggedToWord32(
                        this as *mut CodeStubAssembler,
                        context,
                        TNode::<Object>::new_T::<Numeric>(value),
                    ),
                );
            }
            FLOAT16_ELEMENTS => {
                CodeStubAssembler::StoreElement::<UintPtrT, Float16RawBitsT>(
                    this as *mut CodeStubAssembler,
                    data_ptr,
                    elements_kind,
                    index,
                    CodeStubAssembler::TruncateFloat64ToFloat16(
                        this as *mut CodeStubAssembler,
                        CodeStubAssembler::LoadHeapNumberValue(
                            this as *mut CodeStubAssembler,
                            <CodeAssembler_CheckedNode<Numeric, true>>::to_TNode_HeapObject(
                                &mut CodeAssembler::Cast_T::<Numeric>(
                                    &raw mut (*this).base.base_CodeAssembler,
                                    value,
                                    rt::EMPTY.as_ptr(),
                                ),
                            ),
                        ),
                    ),
                );
            }
            FLOAT32_ELEMENTS => {
                CodeStubAssembler::StoreElement::<UintPtrT, Float32T>(
                    this as *mut CodeStubAssembler,
                    data_ptr,
                    elements_kind,
                    index,
                    CodeAssembler::TruncateFloat64ToFloat32(
                        &raw mut (*this).base.base_CodeAssembler,
                        CodeStubAssembler::LoadHeapNumberValue(
                            this as *mut CodeStubAssembler,
                            <CodeAssembler_CheckedNode<Numeric, true>>::to_TNode_HeapObject(
                                &mut CodeAssembler::Cast_T::<Numeric>(
                                    &raw mut (*this).base.base_CodeAssembler,
                                    value,
                                    rt::EMPTY.as_ptr(),
                                ),
                            ),
                        ),
                    ),
                );
            }
            FLOAT64_ELEMENTS => {
                CodeStubAssembler::StoreElement::<UintPtrT, Float64T>(
                    this as *mut CodeStubAssembler,
                    data_ptr,
                    elements_kind,
                    index,
                    CodeStubAssembler::LoadHeapNumberValue(
                        this as *mut CodeStubAssembler,
                        <CodeAssembler_CheckedNode<Numeric, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<
                            Numeric,
                        >(
                            &raw mut (*this).base.base_CodeAssembler,
                            value,
                            rt::EMPTY.as_ptr(),
                        )),
                    ),
                );
            }
            BIGUINT64_ELEMENTS | BIGINT64_ELEMENTS => {
                CodeStubAssembler::StoreElement_UintPtrT_BigInt(
                    this as *mut CodeStubAssembler,
                    data_ptr,
                    elements_kind,
                    index,
                    CodeAssembler::UncheckedCast::<Numeric, BigInt>(&raw mut (*this).base.base_CodeAssembler, value),
                );
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
    }

    pub unsafe fn StoreJSTypedArrayElementFromPreparedValue_BigInt(
        this: *mut Self,
        context: TNode<Context>,
        typed_array: TNode<JSTypedArray>,
        index: TNode<UintPtrT>,
        prepared_value: TNode<BigInt>,
        elements_kind: ElementsKind,
        if_detached_or_immutable_or_out_of_bounds: *mut CodeAssemblerLabel,
    ) {
        // ToNumber/ToBigInt (or other functions called by the upper level) may
        // execute JavaScript code, which could detach the TypedArray's buffer or make
        // the TypedArray out of bounds.
        let length = CodeStubAssembler::LoadJSTypedArrayLengthAndValidate(
            this as *mut CodeStubAssembler,
            typed_array,
            typed_array_access_mode::kWrite,
            if_detached_or_immutable_or_out_of_bounds,
            __Cr_optional_15d95::<TNode<Int32T>>::__Cr_new_T_389_124fd(CodeAssembler::Int32Constant(
                &raw mut (*this).base.base_CodeAssembler,
                elements_kind as i32,
            )),
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::UintPtrGreaterThanOrEqual(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<WordT>::new_T::<UintPtrT>(index),
                TNode::<WordT>::new_T::<UintPtrT>(length),
            )),
            if_detached_or_immutable_or_out_of_bounds,
            goto_hint::kNone,
        );
        let data_ptr = CodeStubAssembler::LoadJSTypedArrayDataPtr(this as *mut CodeStubAssembler, typed_array);
        CodeStubAssembler::StoreElement_UintPtrT_BigInt(
            this as *mut CodeStubAssembler,
            data_ptr,
            elements_kind,
            index,
            prepared_value,
        );
    }

    pub unsafe fn StoreJSTypedArrayElementFromPreparedValue<TValue: Copy>(
        this: *mut Self,
        context: TNode<Context>,
        typed_array: TNode<JSTypedArray>,
        index: TNode<UintPtrT>,
        prepared_value: TNode<TValue>,
        elements_kind: ElementsKind,
        if_detached_or_immutable_or_out_of_bounds: *mut CodeAssemblerLabel,
    ) {
        // ToNumber/ToBigInt (or other functions called by the upper level) may
        // execute JavaScript code, which could detach the TypedArray's buffer or make
        // the TypedArray out of bounds.
        let length = CodeStubAssembler::LoadJSTypedArrayLengthAndValidate(
            this as *mut CodeStubAssembler,
            typed_array,
            typed_array_access_mode::kWrite,
            if_detached_or_immutable_or_out_of_bounds,
            __Cr_optional_15d95::<TNode<Int32T>>::__Cr_new_T_389_124fd(CodeAssembler::Int32Constant(
                &raw mut (*this).base.base_CodeAssembler,
                elements_kind as i32,
            )),
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::UintPtrGreaterThanOrEqual(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<WordT>::new_T::<UintPtrT>(index),
                TNode::<WordT>::new_T::<UintPtrT>(length),
            )),
            if_detached_or_immutable_or_out_of_bounds,
            goto_hint::kNone,
        );
        let data_ptr = CodeStubAssembler::LoadJSTypedArrayDataPtr(this as *mut CodeStubAssembler, typed_array);
        CodeStubAssembler::StoreElement::<UintPtrT, TValue>(
            this as *mut CodeStubAssembler,
            data_ptr,
            elements_kind,
            index,
            prepared_value,
        );
    }

    pub unsafe fn StoreJSTypedArrayElementFromPreparedValue_Word32T(
        this: *mut Self,
        context: TNode<Context>,
        typed_array: TNode<JSTypedArray>,
        index: TNode<UintPtrT>,
        prepared_value: TNode<Word32T>,
        elements_kind: ElementsKind,
        if_detached_or_immutable_or_out_of_bounds: *mut CodeAssemblerLabel,
    ) {
        // ToNumber/ToBigInt (or other functions called by the upper level) may
        // execute JavaScript code, which could detach the TypedArray's buffer or make
        // the TypedArray out of bounds.
        let length = CodeStubAssembler::LoadJSTypedArrayLengthAndValidate(
            this as *mut CodeStubAssembler,
            typed_array,
            typed_array_access_mode::kWrite,
            if_detached_or_immutable_or_out_of_bounds,
            __Cr_optional_15d95::<TNode<Int32T>>::__Cr_new_T_389_124fd(CodeAssembler::Int32Constant(
                &raw mut (*this).base.base_CodeAssembler,
                elements_kind as i32,
            )),
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::UintPtrGreaterThanOrEqual(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<WordT>::new_T::<UintPtrT>(index),
                TNode::<WordT>::new_T::<UintPtrT>(length),
            )),
            if_detached_or_immutable_or_out_of_bounds,
            goto_hint::kNone,
        );
        let data_ptr = CodeStubAssembler::LoadJSTypedArrayDataPtr(this as *mut CodeStubAssembler, typed_array);
        CodeStubAssembler::StoreElement_UintPtrT_Word32T(
            this as *mut CodeStubAssembler,
            data_ptr,
            elements_kind,
            index,
            prepared_value,
        );
    }

    pub unsafe fn StoreJSTypedArrayElementFromTagged(
        this: *mut Self,
        context: TNode<Context>,
        typed_array: TNode<JSTypedArray>,
        index: TNode<UintPtrT>,
        value: TNode<Object>,
        elements_kind: ElementsKind,
        if_detached_or_immutable_or_out_of_bounds: *mut CodeAssemblerLabel,
    ) {
        match elements_kind {
            UINT8_ELEMENTS
            | INT8_ELEMENTS
            | UINT16_ELEMENTS
            | INT16_ELEMENTS
            | UINT32_ELEMENTS
            | INT32_ELEMENTS
            | UINT8_CLAMPED_ELEMENTS => {
                let prepared_value = CodeStubAssembler::PrepareValueForWriteToTypedArray_Word32T(
                    this as *mut CodeStubAssembler,
                    value,
                    elements_kind,
                    context,
                );
                Self::StoreJSTypedArrayElementFromPreparedValue_Word32T(
                    this,
                    context,
                    typed_array,
                    index,
                    prepared_value,
                    elements_kind,
                    if_detached_or_immutable_or_out_of_bounds,
                );
            }
            FLOAT16_ELEMENTS => {
                let prepared_value = CodeStubAssembler::PrepareValueForWriteToTypedArray_Float16RawBitsT(
                    this as *mut CodeStubAssembler,
                    value,
                    elements_kind,
                    context,
                );
                Self::StoreJSTypedArrayElementFromPreparedValue::<Float16RawBitsT>(
                    this,
                    context,
                    typed_array,
                    index,
                    prepared_value,
                    elements_kind,
                    if_detached_or_immutable_or_out_of_bounds,
                );
            }
            FLOAT32_ELEMENTS => {
                let prepared_value = CodeStubAssembler::PrepareValueForWriteToTypedArray_Float32T(
                    this as *mut CodeStubAssembler,
                    value,
                    elements_kind,
                    context,
                );
                Self::StoreJSTypedArrayElementFromPreparedValue::<Float32T>(
                    this,
                    context,
                    typed_array,
                    index,
                    prepared_value,
                    elements_kind,
                    if_detached_or_immutable_or_out_of_bounds,
                );
            }
            FLOAT64_ELEMENTS => {
                let prepared_value = CodeStubAssembler::PrepareValueForWriteToTypedArray_Float64T(
                    this as *mut CodeStubAssembler,
                    value,
                    elements_kind,
                    context,
                );
                Self::StoreJSTypedArrayElementFromPreparedValue::<Float64T>(
                    this,
                    context,
                    typed_array,
                    index,
                    prepared_value,
                    elements_kind,
                    if_detached_or_immutable_or_out_of_bounds,
                );
            }
            BIGINT64_ELEMENTS | BIGUINT64_ELEMENTS => {
                let prepared_value = CodeStubAssembler::PrepareValueForWriteToTypedArray_BigInt(
                    this as *mut CodeStubAssembler,
                    value,
                    elements_kind,
                    context,
                );
                Self::StoreJSTypedArrayElementFromPreparedValue_BigInt(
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
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
    }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-get-%typedarray%.prototype-@@tostringtag
    pub unsafe fn TypedArrayPrototypeToStringTag(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-get-%typedarray%.prototype-@@tostringtag
        rt::local!(assembler, TypedArrayPrototypeToStringTagAssembler);
        TypedArrayPrototypeToStringTagAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"TypedArrayPrototypeToStringTag".as_ptr(),
            c"../../src/builtins/builtins-typed-array-gen.cc".as_ptr(),
            648,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base, builtin::TypedArrayPrototypeToStringTag);
        TypedArrayPrototypeToStringTagAssembler::GenerateTypedArrayPrototypeToStringTagImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedArrayPrototypeToStringTagAssembler {
    pub base: TypedArrayBuiltinsAssembler,
}

impl rt::Destroy for TypedArrayPrototypeToStringTagAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut TypedArrayPrototypeToStringTagAssembler) {
        TypedArrayPrototypeToStringTagAssembler::dtor(this)
    }
}

impl TypedArrayPrototypeToStringTagAssembler {
    pub unsafe fn GenerateTypedArrayPrototypeToStringTagImpl(this: *mut Self) {
        let receiver = Self::Parameter_Object(
            this,
            Builtin_TypedArrayPrototypeToStringTag_InterfaceDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_24d4f.p() }),
        );
        rt::local!(if_receiverisheapobject, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_receiverisheapobject,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_receiverisheapobject = rt::guard(if_receiverisheapobject);
        rt::local!(return_undefined, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            return_undefined,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _return_undefined = rt::guard(return_undefined);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                &raw mut (*this).base.base,
                TNode::<MaybeObject>::new_T::<Object>(receiver),
            )),
            return_undefined,
            if_receiverisheapobject,
            branch_hint::kNone,
        );
        // Dispatch on the elements kind, offset by
        // FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND.
        const {
            assert!(
                LAST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32 + 1
                    == FIRST_RAB_GSAB_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32
            )
        };
        let kTypedElementsKindCount = (LAST_RAB_GSAB_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32
            - FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32
            + 1) as usize;
        rt::local!(return_uint8array, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            return_uint8array,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _return_uint8array = rt::guard(return_uint8array);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, return_uint8array);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<String_>(CodeAssembler::StringConstant(
                &raw mut (*this).base.base.base_CodeAssembler,
                c"Uint8Array".as_ptr(),
            )),
        );
        rt::local!(return_int8array, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            return_int8array,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _return_int8array = rt::guard(return_int8array);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, return_int8array);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<String_>(CodeAssembler::StringConstant(
                &raw mut (*this).base.base.base_CodeAssembler,
                c"Int8Array".as_ptr(),
            )),
        );
        rt::local!(return_uint16array, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            return_uint16array,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _return_uint16array = rt::guard(return_uint16array);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, return_uint16array);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<String_>(CodeAssembler::StringConstant(
                &raw mut (*this).base.base.base_CodeAssembler,
                c"Uint16Array".as_ptr(),
            )),
        );
        rt::local!(return_int16array, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            return_int16array,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _return_int16array = rt::guard(return_int16array);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, return_int16array);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<String_>(CodeAssembler::StringConstant(
                &raw mut (*this).base.base.base_CodeAssembler,
                c"Int16Array".as_ptr(),
            )),
        );
        rt::local!(return_uint32array, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            return_uint32array,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _return_uint32array = rt::guard(return_uint32array);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, return_uint32array);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<String_>(CodeAssembler::StringConstant(
                &raw mut (*this).base.base.base_CodeAssembler,
                c"Uint32Array".as_ptr(),
            )),
        );
        rt::local!(return_int32array, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            return_int32array,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _return_int32array = rt::guard(return_int32array);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, return_int32array);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<String_>(CodeAssembler::StringConstant(
                &raw mut (*this).base.base.base_CodeAssembler,
                c"Int32Array".as_ptr(),
            )),
        );
        rt::local!(return_biguint64array, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            return_biguint64array,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _return_biguint64array = rt::guard(return_biguint64array);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, return_biguint64array);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<String_>(CodeAssembler::StringConstant(
                &raw mut (*this).base.base.base_CodeAssembler,
                c"BigUint64Array".as_ptr(),
            )),
        );
        rt::local!(return_bigint64array, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            return_bigint64array,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _return_bigint64array = rt::guard(return_bigint64array);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, return_bigint64array);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<String_>(CodeAssembler::StringConstant(
                &raw mut (*this).base.base.base_CodeAssembler,
                c"BigInt64Array".as_ptr(),
            )),
        );
        rt::local!(return_uint8_clampedarray, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            return_uint8_clampedarray,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _return_uint8_clampedarray = rt::guard(return_uint8_clampedarray);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, return_uint8_clampedarray);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<String_>(CodeAssembler::StringConstant(
                &raw mut (*this).base.base.base_CodeAssembler,
                c"Uint8ClampedArray".as_ptr(),
            )),
        );
        rt::local!(return_float32array, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            return_float32array,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _return_float32array = rt::guard(return_float32array);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, return_float32array);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<String_>(CodeAssembler::StringConstant(
                &raw mut (*this).base.base.base_CodeAssembler,
                c"Float32Array".as_ptr(),
            )),
        );
        rt::local!(return_float64array, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            return_float64array,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _return_float64array = rt::guard(return_float64array);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, return_float64array);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<String_>(CodeAssembler::StringConstant(
                &raw mut (*this).base.base.base_CodeAssembler,
                c"Float64Array".as_ptr(),
            )),
        );
        rt::local!(return_float16array, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            return_float16array,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _return_float16array = rt::guard(return_float16array);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, return_float16array);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<String_>(CodeAssembler::StringConstant(
                &raw mut (*this).base.base.base_CodeAssembler,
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
            UINT8_ELEMENTS as i32 - FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32,
            INT8_ELEMENTS as i32 - FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32,
            UINT16_ELEMENTS as i32 - FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32,
            INT16_ELEMENTS as i32 - FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32,
            UINT32_ELEMENTS as i32 - FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32,
            INT32_ELEMENTS as i32 - FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32,
            BIGUINT64_ELEMENTS as i32 - FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32,
            BIGINT64_ELEMENTS as i32 - FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32,
            UINT8_CLAMPED_ELEMENTS as i32 - FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32,
            FLOAT32_ELEMENTS as i32 - FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32,
            FLOAT64_ELEMENTS as i32 - FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32,
            FLOAT16_ELEMENTS as i32 - FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32,
            RAB_GSAB_UINT8_ELEMENTS as i32 - FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32,
            RAB_GSAB_INT8_ELEMENTS as i32 - FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32,
            RAB_GSAB_UINT16_ELEMENTS as i32 - FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32,
            RAB_GSAB_INT16_ELEMENTS as i32 - FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32,
            RAB_GSAB_UINT32_ELEMENTS as i32 - FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32,
            RAB_GSAB_INT32_ELEMENTS as i32 - FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32,
            RAB_GSAB_BIGUINT64_ELEMENTS as i32 - FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32,
            RAB_GSAB_BIGINT64_ELEMENTS as i32 - FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32,
            RAB_GSAB_UINT8_CLAMPED_ELEMENTS as i32 - FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32,
            RAB_GSAB_FLOAT32_ELEMENTS as i32 - FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32,
            RAB_GSAB_FLOAT64_ELEMENTS as i32 - FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32,
            RAB_GSAB_FLOAT16_ELEMENTS as i32 - FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32,
        ];
        // clang-format on

        // We offset the dispatch by FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND, so that
        // this can be turned into a non-sparse table switch for ideal performance.
        CodeStubAssembler::Bind(&raw mut (*this).base.base, if_receiverisheapobject);
        let receiver_heap_object =
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base.base_CodeAssembler,
                receiver,
                rt::EMPTY.as_ptr(),
            ));
        let elements_kind = CodeAssembler::Int32Sub(
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeStubAssembler::LoadElementsKind(&raw mut (*this).base.base, receiver_heap_object),
            CodeAssembler::Int32Constant(
                &raw mut (*this).base.base.base_CodeAssembler,
                FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32,
            ),
        );
        CodeAssembler::Switch(
            &raw mut (*this).base.base.base_CodeAssembler,
            elements_kind.to_Node_ptr(),
            return_undefined,
            &raw mut elements_kinds as *const i32,
            &raw mut elements_kind_labels as *mut *mut CodeAssemblerLabel,
            kTypedElementsKindCount,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, return_undefined);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(
                &raw mut (*this).base.base,
            )),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Builtin_TypedArrayPrototypeToStringTag_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        // https://tc39.es/ecma262/#sec-get-%typedarray%.prototype-@@tostringtag
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        TypedArrayBuiltinsAssembler::ctor(this as *mut TypedArrayBuiltinsAssembler, state);
        // https://tc39.es/ecma262/#sec-get-%typedarray%.prototype-@@tostringtag
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TypedArrayBuiltinsAssembler::dtor(this as *mut TypedArrayBuiltinsAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedArrayBuiltinsAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for TypedArrayBuiltinsAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut TypedArrayBuiltinsAssembler) { TypedArrayBuiltinsAssembler::dtor(this) }
}

impl TypedArrayBuiltinsAssembler {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn IsTrackArrayBufferViewsEnabled(this: *mut Self) -> TNode<BoolT> {
        CodeStubAssembler::LoadRuntimeFlag(
            this as *mut CodeStubAssembler,
            ExternalReference::address_of_track_array_buffer_views_flag(),
        )
    }
}
