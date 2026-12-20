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
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::source_location::source_location;
use crate::src::base::bit_field::{BitField_bool_0_1, BitField_bool_1_1};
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
use crate::src::builtins::copies::lib::__functional::function::__Cr_function_fn_aa4f5;
use crate::src::builtins::copies::lib::__optional::optional::optional_TNode_Int32T;
use crate::src::builtins::copies::lib::__utility::pair::{
    __Cr_make_pair_MachineType_TNode_IntPtrT_ref_MachineType_ref_TNode_IntPtrT_ref_525_37519,
    __Cr_make_pair_MachineType_TNode_RawPtrT_ref_MachineType_ref_TNode_RawPtrT_ref_525_5b7a8,
    __Cr_make_pair_MachineType_TNode_UintPtrT_ref_MachineType_ref_TNode_UintPtrT_ref_525_791a2,
    make_pair_MachineType_32c0, make_pair_MachineType_TNode_Context_ref, make_pair_MachineType_TNode_JSArray_ref,
};
use crate::src::builtins::copies::lib::source_location::{
    __Cr_source_location___impl_value_0eb55, __Cr_source_location___impl_value_10545,
    __Cr_source_location___impl_value_1ea7b, __Cr_source_location___impl_value_24d4f,
    __Cr_source_location___impl_value_3dc9f, __Cr_source_location___impl_value_3f8a0,
    __Cr_source_location___impl_value_56713, __Cr_source_location___impl_value_8f472,
    __Cr_source_location___impl_value_99d7c, __Cr_source_location___impl_value_ae847,
    __Cr_source_location___impl_value_c4700, __Cr_source_location___impl_value_f1fee,
};
use crate::src::builtins::copies::src::base::flags::Flags_AllocationFlag_u8;
use crate::src::builtins::copies::src::codegen::tnode::{
    TNode_BigInt, TNode_ByteArray, TNode_JSAPIObjectWithEmbedderSlots, TNode_JSArrayBuffer, TNode_Numeric,
    TNode_Union_ByteArray_Smi,
};
use crate::src::builtins::copies::src::compiler::code_assembler::{
    CodeAssembler_CheckedNode_Numeric_1, CodeAssembler_CheckedNode_Object_1, TypedCodeAssemblerVariable_IntPtrT,
    TypedCodeAssemblerVariable_Map, TypedCodeAssemblerVariable_UintPtrT,
};
use crate::src::codegen::code_stub_assembler::{CodeStubArguments, CodeStubAssembler, code_stub_assembler_allocation_flag};
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::tnode::{
    TNode_BoolT, TNode_Context, TNode_FixedArray, TNode_Float16RawBitsT, TNode_Float32T, TNode_Float64T,
    TNode_HeapObject, TNode_Int32T, TNode_IntPtrT, TNode_IntegralT, TNode_JSArray, TNode_JSArrayBufferView,
    TNode_JSFunction, TNode_JSTypedArray, TNode_Map, TNode_MaybeObject, TNode_Object, TNode_RawPtrT, TNode_UintPtrT,
    TNode_Word32T, TNode_WordT,
};
use crate::src::common::globals::{TypedArrayAccessMode, branch_hint, goto_hint, kTaggedSize, typed_array_access_mode};
use crate::src::common::message_template::message_template;
use crate::src::compiler::code_assembler::{CodeAssembler, CodeAssemblerLabel, CodeAssemblerState};
use crate::src::copies::lib::__optional::optional::{optional_MachineType, optional_TNode_Object};
use crate::src::objects::contexts::Context;
use crate::src::objects::elements_kind::{
    BIGINT64_ELEMENTS, BIGUINT64_ELEMENTS, ElementsKind, ElementsKindToShiftSize,
    FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND, FLOAT16_ELEMENTS, FLOAT32_ELEMENTS, FLOAT64_ELEMENTS, INT16_ELEMENTS,
    INT32_ELEMENTS, INT8_ELEMENTS, LAST_RAB_GSAB_FIXED_TYPED_ARRAY_ELEMENTS_KIND, RAB_GSAB_BIGINT64_ELEMENTS,
    RAB_GSAB_BIGUINT64_ELEMENTS, RAB_GSAB_FLOAT16_ELEMENTS, RAB_GSAB_FLOAT32_ELEMENTS, RAB_GSAB_FLOAT64_ELEMENTS,
    RAB_GSAB_INT16_ELEMENTS, RAB_GSAB_INT32_ELEMENTS, RAB_GSAB_INT8_ELEMENTS, RAB_GSAB_UINT16_ELEMENTS,
    RAB_GSAB_UINT32_ELEMENTS, RAB_GSAB_UINT8_CLAMPED_ELEMENTS, RAB_GSAB_UINT8_ELEMENTS, UINT16_ELEMENTS,
    UINT32_ELEMENTS, UINT8_CLAMPED_ELEMENTS, UINT8_ELEMENTS,
};
use crate::src::objects::fixed_primitive_array::ByteArray;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_array_buffer::{JSArrayBuffer, JSTypedArray};
use crate::src::objects::js_objects::JSObject;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::runtime::runtime::Runtime;
use std::mem::offset_of;

impl TypedArrayBuiltinsAssembler {
    // Sets the embedder fields to 0 for a TypedArray which is under construction.
    pub unsafe fn SetupTypedArrayEmbedderFields(this: *mut Self, holder: TNode_JSTypedArray) {
        CodeStubAssembler::InitializeJSAPIObjectWithEmbedderSlotsCppHeapWrapperPtr(
            this as *mut CodeStubAssembler,
            TNode_JSAPIObjectWithEmbedderSlots::new_JSTypedArray(holder),
        );
        let mut offset: i32 = JSTypedArray::kHeaderSize;
        while offset < JSTypedArray::kSizeWithEmbedderFields {
            // TODO(v8:10391, saelo): Handle external pointers in EmbedderDataSlot
            CodeStubAssembler::StoreObjectField(
                this as *mut CodeStubAssembler,
                TNode_HeapObject::new_JSTypedArray(holder),
                offset,
                CodeAssembler::SmiConstant(&raw mut (*this).base.base_CodeAssembler, 0),
            );
            offset = offset.wrapping_add(kTaggedSize);
        }
    }

    // Allocate a new ArrayBuffer and initialize it with empty properties and
    // elements.
    // TODO(bmeurer,v8:4153): Rename this and maybe fix up the implementation a bit.
    pub unsafe fn AllocateEmptyOnHeapBuffer(this: *mut Self, context: TNode_Context) -> TNode_JSArrayBuffer {
        let native_context = CodeStubAssembler::LoadNativeContext(this as *mut CodeStubAssembler, context);
        let map = CodeAssembler_CheckedNode_Object_1::to_TNode_Map_Map(&mut CodeAssembler::Cast_Object(
            &raw mut (*this).base.base_CodeAssembler,
            TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                TNode_Context::new_NativeContext(native_context),
                Context::ARRAY_BUFFER_MAP_INDEX as i32,
            ),
            rt::EMPTY.as_ptr(),
        ));
        let empty_fixed_array = TNode_FixedArray::new_ReadOnly_FixedArray(CodeStubAssembler::EmptyFixedArrayConstant(
            this as *mut CodeStubAssembler,
        ));
        let buffer = CodeAssembler::UncheckedCast_JSArrayBuffer_HeapObject(
            &raw mut (*this).base.base_CodeAssembler,
            CodeStubAssembler::Allocate(
                this as *mut CodeStubAssembler,
                JSArrayBuffer::kSizeWithEmbedderFields,
                Flags_AllocationFlag_u8::new_AllocationFlag(code_stub_assembler_allocation_flag::kNone),
            ),
        );
        CodeStubAssembler::StoreMapNoWriteBarrier_TNode_Map(
            this as *mut CodeStubAssembler,
            TNode_HeapObject::new_JSArrayBuffer(buffer),
            map,
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier_FixedArray(
            this as *mut CodeStubAssembler,
            TNode_HeapObject::new_JSArrayBuffer(buffer),
            offset_of!(JSArray, base.base.properties_or_hash_) as i32,
            empty_fixed_array,
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier_FixedArray(
            this as *mut CodeStubAssembler,
            TNode_HeapObject::new_JSArrayBuffer(buffer),
            offset_of!(JSObject, elements_) as i32,
            empty_fixed_array,
        );
        let bitfield_value: i32 = (1 << BitField_bool_0_1::kShift) | (1 << BitField_bool_1_1::kShift);
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier_Int32T(
            this as *mut CodeStubAssembler,
            TNode_HeapObject::new_JSArrayBuffer(buffer),
            offset_of!(JSArrayBuffer, bit_field_) as i32,
            CodeAssembler::Int32Constant(&raw mut (*this).base.base_CodeAssembler, bitfield_value),
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier_Smi(
            this as *mut CodeStubAssembler,
            TNode_HeapObject::new_JSArrayBuffer(buffer),
            offset_of!(JSArrayBuffer, views_or_detach_key_) as i32,
            CodeAssembler::SmiConstant(&raw mut (*this).base.base_CodeAssembler, JSArrayBuffer::kNoView.value()),
        );
        CodeStubAssembler::StoreBoundedSizeToObject(
            this as *mut CodeStubAssembler,
            TNode_HeapObject::new_JSArrayBuffer(buffer),
            offset_of!(JSArrayBuffer, raw_byte_length_) as i32,
            CodeAssembler::UintPtrConstant(&raw mut (*this).base.base_CodeAssembler, 0),
        );
        CodeStubAssembler::StoreBoundedSizeToObject(
            this as *mut CodeStubAssembler,
            TNode_HeapObject::new_JSArrayBuffer(buffer),
            offset_of!(JSArrayBuffer, raw_max_byte_length_) as i32,
            CodeAssembler::UintPtrConstant(&raw mut (*this).base.base_CodeAssembler, 0),
        );
        CodeStubAssembler::StoreSandboxedPointerToObject(
            this as *mut CodeStubAssembler,
            TNode_HeapObject::new_JSArrayBuffer(buffer),
            offset_of!(JSArrayBuffer, backing_store_) as i32,
            CodeStubAssembler::EmptyBackingStoreBufferConstant(this as *mut CodeStubAssembler),
        );
        // When pointer compression is enabled, the extension slot contains a
        // (lazily-initialized) external pointer handle.
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier_ExternalPointerHandleT(
            this as *mut CodeStubAssembler,
            TNode_HeapObject::new_JSArrayBuffer(buffer),
            offset_of!(JSArrayBuffer, extension_) as i32,
            CodeAssembler::ExternalPointerHandleNullConstant(&raw mut (*this).base.base_CodeAssembler),
        );
        CodeStubAssembler::InitializeJSAPIObjectWithEmbedderSlotsCppHeapWrapperPtr(
            this as *mut CodeStubAssembler,
            TNode_JSAPIObjectWithEmbedderSlots::new_JSArrayBuffer(buffer),
        );
        let mut offset: i32 = JSArrayBuffer::kHeaderSize;
        while offset < JSArrayBuffer::kSizeWithEmbedderFields {
            // TODO(v8:10391, saelo): Handle external pointers in EmbedderDataSlot
            CodeStubAssembler::StoreObjectFieldNoWriteBarrier_Smi(
                this as *mut CodeStubAssembler,
                TNode_HeapObject::new_JSArrayBuffer(buffer),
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
        let mut assembler = rt::room!(TypedArrayBaseConstructorAssembler);
        TypedArrayBaseConstructorAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"TypedArrayBaseConstructor".as_ptr(),
            c"../../src/builtins/builtins-typed-array-gen.cc".as_ptr(),
            99,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::TypedArrayBaseConstructor);
        TypedArrayBaseConstructorAssembler::GenerateTypedArrayBaseConstructorImpl(&raw mut assembler);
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
    ) -> TNode_Context {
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
    pub unsafe fn TypedArrayConstructor(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(TypedArrayConstructorAssembler);
        TypedArrayConstructorAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"TypedArrayConstructor".as_ptr(),
            c"../../src/builtins/builtins-typed-array-gen.cc".as_ptr(),
            106,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::TypedArrayConstructor);
        TypedArrayConstructorAssembler::GenerateTypedArrayConstructorImpl(&raw mut assembler);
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
            TNode_Word32T::new_Int32T(Self::UncheckedParameter_Int32T(
                this,
                Builtin_TypedArrayConstructor_InterfaceDescriptor::kJSActualArgumentsCount,
            )),
        );
        let mut args = rt::room!(CodeStubArguments);
        CodeStubArguments::ctor_CodeStubAssembler_ptr_TNode_IntPtrT(&raw mut args, &raw mut (*this).base.base, argc);
        let arg1 = TNode_Object::new_JSAny(CodeStubArguments::GetOptionalArgumentValue(&raw mut args, 0));
        let arg2 = TNode_Object::new_JSAny(CodeStubArguments::GetOptionalArgumentValue(&raw mut args, 1));
        let arg3 = TNode_Object::new_JSAny(CodeStubArguments::GetOptionalArgumentValue(&raw mut args, 2));
        // If NewTarget is undefined, throw a TypeError exception.
        // All the TypedArray constructors have this as the first step:
        // https://tc39.es/ecma262/#sec-typedarray-constructors
        let mut throwtypeerror = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut throwtypeerror,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _throwtypeerror = rt::guard(&raw mut throwtypeerror);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsUndefined(
                &raw mut (*this).base.base,
                new_target,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c4700.p() }),
            )),
            &raw mut throwtypeerror,
            goto_hint::kNone,
        );
        let result = CodeAssembler::CallBuiltin_JSAny_a5a3(
            &raw mut (*this).base.base.base_CodeAssembler,
            builtin::CreateTypedArray,
            TNode_Object::new_Context(context),
            target,
            new_target,
            arg1,
            arg2,
            arg3,
        );
        CodeStubArguments::PopAndReturn(&raw mut args, result);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut throwtypeerror);
        let name = CodeAssembler_CheckedNode_Object_1::to_TNode_String__String_(&mut CodeAssembler::Cast_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssembler::CallRuntime_Object_TNode_JSFunction(
                &raw mut (*this).base.base.base_CodeAssembler,
                Runtime::kGetFunctionName,
                TNode_Object::new_Context(context),
                target,
            ),
            rt::EMPTY.as_ptr(),
        ));
        CodeStubAssembler::ThrowTypeError_optional_TNode_Object(
            &raw mut (*this).base.base,
            context,
            message_template::kConstructorNotFunction,
            optional_TNode_Object::new_TNode_String__ref_0(name),
            optional_TNode_Object::new_nullopt_t(nullopt),
            optional_TNode_Object::new_nullopt_t(nullopt),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_TypedArrayConstructor_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSFunction(
        this: *mut Self,
        index: Builtin_TypedArrayConstructor_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_JSFunction {
        CodeAssembler::Parameter_JSFunction(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Builtin_TypedArrayConstructor_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        TypedArrayBuiltinsAssembler::ctor(this as *mut TypedArrayBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Int32T(
        this: *mut Self,
        index: Builtin_TypedArrayConstructor_InterfaceDescriptor_ParameterIndices,
    ) -> TNode_Int32T {
        CodeAssembler::UncheckedParameter_Int32T(&raw mut (*this).base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TypedArrayBuiltinsAssembler::dtor(this as *mut TypedArrayBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn TypedArrayPrototypeByteLength(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(TypedArrayPrototypeByteLengthAssembler);
        TypedArrayPrototypeByteLengthAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"TypedArrayPrototypeByteLength".as_ptr(),
            c"../../src/builtins/builtins-typed-array-gen.cc".as_ptr(),
            137,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::TypedArrayPrototypeByteLength);
        TypedArrayPrototypeByteLengthAssembler::GenerateTypedArrayPrototypeByteLengthImpl(&raw mut assembler);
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
        let mut variable_length = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut variable_length,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _variable_length = rt::guard(&raw mut variable_length);
        let mut normal = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut normal,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _normal = rt::guard(&raw mut normal);
        let mut zero = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut zero,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _zero = rt::guard(&raw mut zero);
        // Check if the {receiver} is actually a JSTypedArray.
        CodeStubAssembler::ThrowIfNotJSTypedArray(
            &raw mut (*this).base.base,
            context,
            receiver,
            &raw mut zero,
            kMethodName,
        );
        let receiver_array =
            CodeAssembler_CheckedNode_Object_1::to_TNode_JSTypedArray_JSTypedArray(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base.base_CodeAssembler,
                receiver,
                rt::EMPTY.as_ptr(),
            ));
        let receiver_buffer = CodeStubAssembler::LoadJSArrayBufferViewBuffer(
            &raw mut (*this).base.base,
            TNode_JSArrayBufferView::new_JSTypedArray(receiver_array),
        );
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(TorqueGeneratedExportedMacrosAssembler::IsVariableLengthJSArrayBufferView(
                &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
                TNode_JSArrayBufferView::new_JSTypedArray(receiver_array),
            )),
            &raw mut variable_length,
            &raw mut normal,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut variable_length);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_Object::new_Number(CodeStubAssembler::ChangeUintPtrToTagged(
                &raw mut (*this).base.base,
                CodeStubAssembler::LoadVariableLengthJSTypedArrayByteLength(
                    &raw mut (*this).base.base,
                    context,
                    receiver_array,
                    receiver_buffer,
                ),
            )),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut normal);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(TorqueGeneratedExportedMacrosAssembler::IsDetachedBuffer(
                &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
                receiver_buffer,
            )),
            &raw mut zero,
            goto_hint::kNone,
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_Object::new_Number(CodeStubAssembler::ChangeUintPtrToTagged(
                &raw mut (*this).base.base,
                CodeStubAssembler::LoadJSArrayBufferViewByteLength(
                    &raw mut (*this).base.base,
                    TNode_JSArrayBufferView::new_JSTypedArray(receiver_array),
                ),
            )),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut zero);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_Object::new_Smi(CodeAssembler::SmiConstant(&raw mut (*this).base.base.base_CodeAssembler, 0)),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_TypedArrayPrototypeByteLength_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Builtin_TypedArrayPrototypeByteLength_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        TypedArrayBuiltinsAssembler::ctor(this as *mut TypedArrayBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TypedArrayBuiltinsAssembler::dtor(this as *mut TypedArrayBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn TypedArrayPrototypeByteOffset(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(TypedArrayPrototypeByteOffsetAssembler);
        TypedArrayPrototypeByteOffsetAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"TypedArrayPrototypeByteOffset".as_ptr(),
            c"../../src/builtins/builtins-typed-array-gen.cc".as_ptr(),
            171,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::TypedArrayPrototypeByteOffset);
        TypedArrayPrototypeByteOffsetAssembler::GenerateTypedArrayPrototypeByteOffsetImpl(&raw mut assembler);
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
        let mut detached_or_oob = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut detached_or_oob,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _detached_or_oob = rt::guard(&raw mut detached_or_oob);
        let mut not_detached_nor_oob = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut not_detached_nor_oob,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _not_detached_nor_oob = rt::guard(&raw mut not_detached_nor_oob);
        // Check if the {receiver} is actually a JSTypedArray.
        CodeStubAssembler::ThrowIfNotJSTypedArray(
            &raw mut (*this).base.base,
            context,
            receiver,
            &raw mut detached_or_oob,
            kMethodName,
        );
        // Default to zero if the {receiver}s buffer was detached / out of bounds.
        CodeStubAssembler::IsJSArrayBufferViewDetachedOrOutOfBounds(
            &raw mut (*this).base.base,
            CodeAssembler_CheckedNode_Object_1::to_TNode_JSArrayBufferView_JSArrayBufferView(
                &mut CodeAssembler::Cast_Object(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    receiver,
                    rt::EMPTY.as_ptr(),
                ),
            ),
            &raw mut detached_or_oob,
            &raw mut not_detached_nor_oob,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut detached_or_oob);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_Object::new_Number(CodeStubAssembler::ChangeUintPtrToTagged(
                &raw mut (*this).base.base,
                CodeAssembler::UintPtrConstant(&raw mut (*this).base.base.base_CodeAssembler, 0),
            )),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut not_detached_nor_oob);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_Object::new_Number(CodeStubAssembler::ChangeUintPtrToTagged(
                &raw mut (*this).base.base,
                CodeStubAssembler::LoadJSArrayBufferViewByteOffset(
                    &raw mut (*this).base.base,
                    CodeAssembler_CheckedNode_Object_1::to_TNode_JSArrayBufferView_JSArrayBufferView(
                        &mut CodeAssembler::Cast_Object(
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
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Builtin_TypedArrayPrototypeByteOffset_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        TypedArrayBuiltinsAssembler::ctor(this as *mut TypedArrayBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TypedArrayBuiltinsAssembler::dtor(this as *mut TypedArrayBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn TypedArrayPrototypeLength(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(TypedArrayPrototypeLengthAssembler);
        TypedArrayPrototypeLengthAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"TypedArrayPrototypeLength".as_ptr(),
            c"../../src/builtins/builtins-typed-array-gen.cc".as_ptr(),
            193,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::TypedArrayPrototypeLength);
        TypedArrayPrototypeLengthAssembler::GenerateTypedArrayPrototypeLengthImpl(&raw mut assembler);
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
        let mut detached = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut detached,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _detached = rt::guard(&raw mut detached);
        let mut end = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut end,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _end = rt::guard(&raw mut end);
        // Check if the {receiver} is actually a JSTypedArray.
        CodeStubAssembler::ThrowIfNotJSTypedArray(
            &raw mut (*this).base.base,
            context,
            receiver,
            &raw mut detached,
            kMethodName,
        );
        let receiver_array =
            CodeAssembler_CheckedNode_Object_1::to_TNode_JSTypedArray_JSTypedArray(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base.base_CodeAssembler,
                receiver,
                rt::EMPTY.as_ptr(),
            ));
        let mut length = rt::room!(TypedCodeAssemblerVariable_UintPtrT);
        TypedCodeAssemblerVariable_UintPtrT::ctor(&raw mut length, &raw mut (*this).base.base.base_CodeAssembler);
        let _length = rt::guard(&raw mut length);
        TypedCodeAssemblerVariable_UintPtrT::op_assign(
            &raw mut length,
            CodeStubAssembler::LoadJSTypedArrayLengthAndValidate(
                &raw mut (*this).base.base,
                receiver_array,
                typed_array_access_mode::kRead,
                &raw mut detached,
                optional_TNode_Int32T::new(nullopt),
            ),
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_Object::new_Number(CodeStubAssembler::ChangeUintPtrToTagged(
                &raw mut (*this).base.base,
                TypedCodeAssemblerVariable_UintPtrT::value(&raw const length),
            )),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut detached);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_Object::new_Number(CodeStubAssembler::ChangeUintPtrToTagged(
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
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Builtin_TypedArrayPrototypeLength_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        TypedArrayBuiltinsAssembler::ctor(this as *mut TypedArrayBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TypedArrayBuiltinsAssembler::dtor(this as *mut TypedArrayBuiltinsAssembler); }
}

impl TypedArrayBuiltinsAssembler {
    pub unsafe fn IsUint8ElementsKind(this: *mut Self, kind: TNode_Int32T) -> TNode_BoolT {
        CodeAssembler::Word32Or(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::Word32Or(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler::Word32Equal_TNode_Word32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_Word32T::new_Int32T(kind),
                    TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                        &raw mut (*this).base.base_CodeAssembler,
                        UINT8_ELEMENTS as i32,
                    )),
                ),
                CodeAssembler::Word32Equal_TNode_Word32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_Word32T::new_Int32T(kind),
                    TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                        &raw mut (*this).base.base_CodeAssembler,
                        UINT8_CLAMPED_ELEMENTS as i32,
                    )),
                ),
            ),
            CodeAssembler::Word32Or(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler::Word32Equal_TNode_Word32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_Word32T::new_Int32T(kind),
                    TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                        &raw mut (*this).base.base_CodeAssembler,
                        RAB_GSAB_UINT8_ELEMENTS as i32,
                    )),
                ),
                CodeAssembler::Word32Equal_TNode_Word32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_Word32T::new_Int32T(kind),
                    TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                        &raw mut (*this).base.base_CodeAssembler,
                        RAB_GSAB_UINT8_CLAMPED_ELEMENTS as i32,
                    )),
                ),
            ),
        )
    }

    pub unsafe fn IsBigInt64ElementsKind(this: *mut Self, kind: TNode_Int32T) -> TNode_BoolT {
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

    pub unsafe fn GetTypedArrayElementSize(this: *mut Self, elements_kind: TNode_Int32T) -> TNode_IntPtrT {
        let mut element_size = rt::room!(TypedCodeAssemblerVariable_IntPtrT);
        TypedCodeAssemblerVariable_IntPtrT::ctor(&raw mut element_size, &raw mut (*this).base.base_CodeAssembler);
        let _element_size = rt::guard(&raw mut element_size);
        {
            rt::large_temp!(t_1, __Cr_function_fn_aa4f5);
            Self::DispatchTypedArrayByElementsKind(this, TNode_Word32T::new_Int32T(elements_kind), {
                __Cr_function_fn_aa4f5::__Cr_ctor_Lambda_void_Lambda_647_f0d15(
                    t_1.p(),
                    TypedArrayBuiltinsAssembler_GetTypedArrayElementSize_Lambda {
                        element_size: &raw mut element_size,
                        this_: this,
                    },
                );
                t_1.live()
            });
        }
        TypedCodeAssemblerVariable_IntPtrT::value(&raw const element_size)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedArrayBuiltinsAssembler_GetTypedArrayElementSize_Lambda {
    pub element_size: *mut TypedCodeAssemblerVariable_IntPtrT,
    pub this_: *mut TypedArrayBuiltinsAssembler,
}

impl TypedArrayBuiltinsAssembler_GetTypedArrayElementSize_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, el_kind: ElementsKind, size: i32, typed_array_fun_index: i32) {
        TypedCodeAssemblerVariable_IntPtrT::op_assign(
            (*this).element_size,
            CodeAssembler::IntPtrConstant(&raw mut (*(*this).this_).base.base_CodeAssembler, size as isize),
        );
    }
}

impl TypedArrayBuiltinsAssembler {
    pub unsafe fn GetTypedArrayElementsInfo_TNode_JSTypedArray(
        this: *mut Self,
        typed_array: TNode_JSTypedArray,
    ) -> TorqueStructTypedArrayElementsInfo {
        Self::GetTypedArrayElementsInfo(
            this,
            CodeStubAssembler::LoadMap(this as *mut CodeStubAssembler, TNode_HeapObject::new_JSTypedArray(typed_array)),
        )
    }

    pub unsafe fn GetTypedArrayElementsInfo(this: *mut Self, map: TNode_Map) -> TorqueStructTypedArrayElementsInfo {
        let elements_kind = CodeStubAssembler::LoadMapElementsKind(this as *mut CodeStubAssembler, map);
        let mut var_size_log2 = rt::room!(TypedCodeAssemblerVariable_UintPtrT);
        TypedCodeAssemblerVariable_UintPtrT::ctor(&raw mut var_size_log2, &raw mut (*this).base.base_CodeAssembler);
        let _var_size_log2 = rt::guard(&raw mut var_size_log2);
        let mut var_map = rt::room!(TypedCodeAssemblerVariable_Map);
        TypedCodeAssemblerVariable_Map::ctor(&raw mut var_map, &raw mut (*this).base.base_CodeAssembler);
        let _var_map = rt::guard(&raw mut var_map);
        let roots = ReadOnlyRoots::new_Isolate_ptr(CodeAssembler::isolate(&raw const (*this).base.base_CodeAssembler));
        {
            rt::large_temp!(t_1, __Cr_function_fn_aa4f5);
            Self::DispatchTypedArrayByElementsKind(this, TNode_Word32T::new_Int32T(elements_kind), {
                __Cr_function_fn_aa4f5::__Cr_ctor_Lambda_void_Lambda_647_543a6(
                    t_1.p(),
                    TypedArrayBuiltinsAssembler_GetTypedArrayElementsInfo_Lambda {
                        var_size_log2: &raw mut var_size_log2,
                        this_: this,
                    },
                );
                t_1.live()
            });
        }
        TorqueStructTypedArrayElementsInfo {
            sizeLog2: TypedCodeAssemblerVariable_UintPtrT::value(&raw const var_size_log2),
            kind: elements_kind,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedArrayBuiltinsAssembler_GetTypedArrayElementsInfo_Lambda {
    pub var_size_log2: *mut TypedCodeAssemblerVariable_UintPtrT,
    pub this_: *mut TypedArrayBuiltinsAssembler,
}

impl TypedArrayBuiltinsAssembler_GetTypedArrayElementsInfo_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, kind: ElementsKind, size: i32, typed_array_fun_index: i32) {
        TypedCodeAssemblerVariable_UintPtrT::op_assign(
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
        context: TNode_Context,
        exemplar: TNode_JSTypedArray,
    ) -> TNode_JSFunction {
        let mut context_slot = rt::room!(TypedCodeAssemblerVariable_IntPtrT);
        TypedCodeAssemblerVariable_IntPtrT::ctor(&raw mut context_slot, &raw mut (*this).base.base_CodeAssembler);
        let _context_slot = rt::guard(&raw mut context_slot);
        let elements_kind = CodeStubAssembler::LoadElementsKind(
            this as *mut CodeStubAssembler,
            TNode_HeapObject::new_JSTypedArray(exemplar),
        );
        {
            rt::large_temp!(t_1, __Cr_function_fn_aa4f5);
            Self::DispatchTypedArrayByElementsKind(this, TNode_Word32T::new_Int32T(elements_kind), {
                __Cr_function_fn_aa4f5::__Cr_ctor_Lambda_void_Lambda_647_df7fa(
                    t_1.p(),
                    TypedArrayBuiltinsAssembler_GetDefaultConstructor_Lambda {
                        context_slot: &raw mut context_slot,
                        this_: this,
                    },
                );
                t_1.live()
            });
        }
        CodeAssembler_CheckedNode_Object_1::to_TNode_JSFunction_JSFunction(&mut CodeAssembler::Cast_Object(
            &raw mut (*this).base.base_CodeAssembler,
            TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_TNode_IntPtrT(
                &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                TNode_Context::new_NativeContext(CodeStubAssembler::LoadNativeContext(
                    this as *mut CodeStubAssembler,
                    context,
                )),
                TypedCodeAssemblerVariable_IntPtrT::value(&raw const context_slot),
            ),
            rt::EMPTY.as_ptr(),
        ))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedArrayBuiltinsAssembler_GetDefaultConstructor_Lambda {
    pub context_slot: *mut TypedCodeAssemblerVariable_IntPtrT,
    pub this_: *mut TypedArrayBuiltinsAssembler,
}

impl TypedArrayBuiltinsAssembler_GetDefaultConstructor_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, el_kind: ElementsKind, size: i32, typed_array_function_index: i32) {
        TypedCodeAssemblerVariable_IntPtrT::op_assign(
            (*this).context_slot,
            CodeAssembler::IntPtrConstant(
                &raw mut (*(*this).this_).base.base_CodeAssembler,
                typed_array_function_index as isize,
            ),
        );
    }
}

impl TypedArrayBuiltinsAssembler {
    pub unsafe fn PartiallyValidateTypedArrayMaybeOOB(
        this: *mut Self,
        context: TNode_Context,
        obj: TNode_Object,
        method_name: *const i8,
        access_mode: TypedArrayAccessMode,
    ) -> TNode_JSTypedArray {
        let mut success = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut success,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _success = rt::guard(&raw mut success);
        let mut fail = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut fail,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _fail = rt::guard(&raw mut fail);
        // If it is not a typed array, throw
        CodeStubAssembler::ThrowIfNotJSTypedArray(
            this as *mut CodeStubAssembler,
            context,
            obj,
            &raw mut fail,
            method_name,
        );
        // If the typed array's buffer is detached or immutable, throw
        let buffer = CodeStubAssembler::LoadJSArrayBufferViewBuffer(
            this as *mut CodeStubAssembler,
            CodeAssembler_CheckedNode_Object_1::to_TNode_JSArrayBufferView_JSArrayBufferView(
                &mut CodeAssembler::Cast_Object(&raw mut (*this).base.base_CodeAssembler, obj, rt::EMPTY.as_ptr()),
            ),
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(TorqueGeneratedExportedMacrosAssembler::IsDetachedBuffer(
                &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                buffer,
            )),
            &raw mut fail,
            goto_hint::kNone,
        );
        if access_mode == typed_array_access_mode::kWrite {
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(TorqueGeneratedExportedMacrosAssembler::IsImmutableArrayBuffer(
                    &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                    buffer,
                )),
                &raw mut fail,
                goto_hint::kNone,
            );
        }
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut success);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut fail);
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
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut success);
        CodeAssembler_CheckedNode_Object_1::to_TNode_JSTypedArray_JSTypedArray(&mut CodeAssembler::Cast_Object(
            &raw mut (*this).base.base_CodeAssembler,
            obj,
            rt::EMPTY.as_ptr(),
        ))
    }

    pub unsafe fn ValidateTypedArrayAndGetLength(
        this: *mut Self,
        context: TNode_Context,
        obj: TNode_Object,
        method_name: *const i8,
        access_mode: TypedArrayAccessMode,
    ) -> TNode_UintPtrT {
        let mut success = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut success,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _success = rt::guard(&raw mut success);
        let mut fail = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut fail,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _fail = rt::guard(&raw mut fail);
        // If it is not a typed array, throw
        CodeStubAssembler::ThrowIfNotJSTypedArray(
            this as *mut CodeStubAssembler,
            context,
            obj,
            &raw mut fail,
            method_name,
        );
        let length =
            CodeStubAssembler::LoadJSTypedArrayLengthAndValidate(
                this as *mut CodeStubAssembler,
                CodeAssembler_CheckedNode_Object_1::to_TNode_JSTypedArray_JSTypedArray(
                    &mut CodeAssembler::Cast_Object(&raw mut (*this).base.base_CodeAssembler, obj, rt::EMPTY.as_ptr()),
                ),
                access_mode,
                &raw mut fail,
                optional_TNode_Int32T::new(nullopt),
            );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut success);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut fail);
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
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut success);
        length
    }

    pub unsafe fn CallCMemmove(
        this: *mut Self,
        dest_ptr: TNode_RawPtrT,
        src_ptr: TNode_RawPtrT,
        byte_length: TNode_UintPtrT,
    ) {
        let memmove = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::libc_memmove_function(),
        );
        CodeAssembler::CallCFunction_023a(
            &raw mut (*this).base.base_CodeAssembler,
            memmove.to_Node_ptr(),
            optional_MachineType::new_MachineType_0(MachineType::AnyTagged()),
            __Cr_make_pair_MachineType_TNode_RawPtrT_ref_MachineType_ref_TNode_RawPtrT_ref_525_5b7a8(
                MachineType::Pointer(),
                dest_ptr,
            ),
            __Cr_make_pair_MachineType_TNode_RawPtrT_ref_MachineType_ref_TNode_RawPtrT_ref_525_5b7a8(
                MachineType::Pointer(),
                src_ptr,
            ),
            __Cr_make_pair_MachineType_TNode_UintPtrT_ref_MachineType_ref_TNode_UintPtrT_ref_525_791a2(
                MachineType::UintPtr(),
                byte_length,
            ),
        );
    }

    pub unsafe fn CallCRelaxedMemmove(
        this: *mut Self,
        dest_ptr: TNode_RawPtrT,
        src_ptr: TNode_RawPtrT,
        byte_length: TNode_UintPtrT,
    ) {
        let memmove = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::relaxed_memmove_function(),
        );
        CodeAssembler::CallCFunction_023a(
            &raw mut (*this).base.base_CodeAssembler,
            memmove.to_Node_ptr(),
            optional_MachineType::new_MachineType_0(MachineType::AnyTagged()),
            __Cr_make_pair_MachineType_TNode_RawPtrT_ref_MachineType_ref_TNode_RawPtrT_ref_525_5b7a8(
                MachineType::Pointer(),
                dest_ptr,
            ),
            __Cr_make_pair_MachineType_TNode_RawPtrT_ref_MachineType_ref_TNode_RawPtrT_ref_525_5b7a8(
                MachineType::Pointer(),
                src_ptr,
            ),
            __Cr_make_pair_MachineType_TNode_UintPtrT_ref_MachineType_ref_TNode_UintPtrT_ref_525_791a2(
                MachineType::UintPtr(),
                byte_length,
            ),
        );
    }

    pub unsafe fn CallCMemcpy(
        this: *mut Self,
        dest_ptr: TNode_RawPtrT,
        src_ptr: TNode_RawPtrT,
        byte_length: TNode_UintPtrT,
    ) {
        let memcpy = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::libc_memcpy_function(),
        );
        CodeAssembler::CallCFunction_023a(
            &raw mut (*this).base.base_CodeAssembler,
            memcpy.to_Node_ptr(),
            optional_MachineType::new_MachineType_0(MachineType::AnyTagged()),
            __Cr_make_pair_MachineType_TNode_RawPtrT_ref_MachineType_ref_TNode_RawPtrT_ref_525_5b7a8(
                MachineType::Pointer(),
                dest_ptr,
            ),
            __Cr_make_pair_MachineType_TNode_RawPtrT_ref_MachineType_ref_TNode_RawPtrT_ref_525_5b7a8(
                MachineType::Pointer(),
                src_ptr,
            ),
            __Cr_make_pair_MachineType_TNode_UintPtrT_ref_MachineType_ref_TNode_UintPtrT_ref_525_791a2(
                MachineType::UintPtr(),
                byte_length,
            ),
        );
    }

    pub unsafe fn CallCRelaxedMemcpy(
        this: *mut Self,
        dest_ptr: TNode_RawPtrT,
        src_ptr: TNode_RawPtrT,
        byte_length: TNode_UintPtrT,
    ) {
        let relaxed_memcpy = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::relaxed_memcpy_function(),
        );
        CodeAssembler::CallCFunction_023a(
            &raw mut (*this).base.base_CodeAssembler,
            relaxed_memcpy.to_Node_ptr(),
            optional_MachineType::new_MachineType_0(MachineType::AnyTagged()),
            __Cr_make_pair_MachineType_TNode_RawPtrT_ref_MachineType_ref_TNode_RawPtrT_ref_525_5b7a8(
                MachineType::Pointer(),
                dest_ptr,
            ),
            __Cr_make_pair_MachineType_TNode_RawPtrT_ref_MachineType_ref_TNode_RawPtrT_ref_525_5b7a8(
                MachineType::Pointer(),
                src_ptr,
            ),
            __Cr_make_pair_MachineType_TNode_UintPtrT_ref_MachineType_ref_TNode_UintPtrT_ref_525_791a2(
                MachineType::UintPtr(),
                byte_length,
            ),
        );
    }

    pub unsafe fn CallCMemset(this: *mut Self, dest_ptr: TNode_RawPtrT, value: TNode_IntPtrT, length: TNode_UintPtrT) {
        let memset = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::libc_memset_function(),
        );
        CodeAssembler::CallCFunction_d484(
            &raw mut (*this).base.base_CodeAssembler,
            memset.to_Node_ptr(),
            optional_MachineType::new_MachineType_0(MachineType::AnyTagged()),
            __Cr_make_pair_MachineType_TNode_RawPtrT_ref_MachineType_ref_TNode_RawPtrT_ref_525_5b7a8(
                MachineType::Pointer(),
                dest_ptr,
            ),
            __Cr_make_pair_MachineType_TNode_IntPtrT_ref_MachineType_ref_TNode_IntPtrT_ref_525_37519(
                MachineType::IntPtr(),
                value,
            ),
            __Cr_make_pair_MachineType_TNode_UintPtrT_ref_MachineType_ref_TNode_UintPtrT_ref_525_791a2(
                MachineType::UintPtr(),
                length,
            ),
        );
    }

    pub unsafe fn CallCCopyFastNumberJSArrayElementsToTypedArray(
        this: *mut Self,
        context: TNode_Context,
        source: TNode_JSArray,
        dest: TNode_JSTypedArray,
        source_length: TNode_UintPtrT,
        offset: TNode_UintPtrT,
    ) {
        let f = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::copy_fast_number_jsarray_elements_to_typed_array(),
        );
        CodeAssembler::CallCFunction_59f7(
            &raw mut (*this).base.base_CodeAssembler,
            f.to_Node_ptr(),
            optional_MachineType::new_MachineType_0(MachineType::AnyTagged()),
            make_pair_MachineType_TNode_Context_ref(MachineType::AnyTagged(), context),
            make_pair_MachineType_TNode_JSArray_ref(MachineType::AnyTagged(), source),
            make_pair_MachineType_32c0(MachineType::AnyTagged(), dest),
            __Cr_make_pair_MachineType_TNode_UintPtrT_ref_MachineType_ref_TNode_UintPtrT_ref_525_791a2(
                MachineType::UintPtr(),
                source_length,
            ),
            __Cr_make_pair_MachineType_TNode_UintPtrT_ref_MachineType_ref_TNode_UintPtrT_ref_525_791a2(
                MachineType::UintPtr(),
                offset,
            ),
        );
    }

    pub unsafe fn CallCCopyTypedArrayElementsToTypedArray(
        this: *mut Self,
        source: TNode_JSTypedArray,
        dest: TNode_JSTypedArray,
        source_length: TNode_UintPtrT,
        offset: TNode_UintPtrT,
    ) {
        let f = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::copy_typed_array_elements_to_typed_array(),
        );
        CodeAssembler::CallCFunction_6549(
            &raw mut (*this).base.base_CodeAssembler,
            f.to_Node_ptr(),
            optional_MachineType::new_MachineType_0(MachineType::AnyTagged()),
            make_pair_MachineType_32c0(MachineType::AnyTagged(), source),
            make_pair_MachineType_32c0(MachineType::AnyTagged(), dest),
            __Cr_make_pair_MachineType_TNode_UintPtrT_ref_MachineType_ref_TNode_UintPtrT_ref_525_791a2(
                MachineType::UintPtr(),
                source_length,
            ),
            __Cr_make_pair_MachineType_TNode_UintPtrT_ref_MachineType_ref_TNode_UintPtrT_ref_525_791a2(
                MachineType::UintPtr(),
                offset,
            ),
        );
    }

    pub unsafe fn CallCCopyTypedArrayElementsSlice(
        this: *mut Self,
        source: TNode_JSTypedArray,
        dest: TNode_JSTypedArray,
        start: TNode_UintPtrT,
        end: TNode_UintPtrT,
    ) {
        let f = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::copy_typed_array_elements_slice(),
        );
        CodeAssembler::CallCFunction_6549(
            &raw mut (*this).base.base_CodeAssembler,
            f.to_Node_ptr(),
            optional_MachineType::new_MachineType_0(MachineType::AnyTagged()),
            make_pair_MachineType_32c0(MachineType::AnyTagged(), source),
            make_pair_MachineType_32c0(MachineType::AnyTagged(), dest),
            __Cr_make_pair_MachineType_TNode_UintPtrT_ref_MachineType_ref_TNode_UintPtrT_ref_525_791a2(
                MachineType::UintPtr(),
                start,
            ),
            __Cr_make_pair_MachineType_TNode_UintPtrT_ref_MachineType_ref_TNode_UintPtrT_ref_525_791a2(
                MachineType::UintPtr(),
                end,
            ),
        );
    }

    pub unsafe fn DispatchTypedArrayByElementsKind(
        this: *mut Self,
        elements_kind: TNode_Word32T,
        case_function: *const __Cr_function_fn_aa4f5,
    ) {
        let mut next = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut next,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _next = rt::guard(&raw mut next);
        let mut if_unknown_type = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_unknown_type,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _if_unknown_type = rt::guard(&raw mut if_unknown_type);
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
        let mut if_uint8array = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_uint8array,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_uint8array = rt::guard(&raw mut if_uint8array);
        let mut if_int8array = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_int8array,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_int8array = rt::guard(&raw mut if_int8array);
        let mut if_uint16array = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_uint16array,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_uint16array = rt::guard(&raw mut if_uint16array);
        let mut if_int16array = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_int16array,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_int16array = rt::guard(&raw mut if_int16array);
        let mut if_uint32array = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_uint32array,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_uint32array = rt::guard(&raw mut if_uint32array);
        let mut if_int32array = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_int32array,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_int32array = rt::guard(&raw mut if_int32array);
        let mut if_biguint64array = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_biguint64array,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_biguint64array = rt::guard(&raw mut if_biguint64array);
        let mut if_bigint64array = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_bigint64array,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_bigint64array = rt::guard(&raw mut if_bigint64array);
        let mut if_uint8_clampedarray = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_uint8_clampedarray,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_uint8_clampedarray = rt::guard(&raw mut if_uint8_clampedarray);
        let mut if_float32array = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_float32array,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_float32array = rt::guard(&raw mut if_float32array);
        let mut if_float64array = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_float64array,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_float64array = rt::guard(&raw mut if_float64array);
        let mut if_float16array = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_float16array,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_float16array = rt::guard(&raw mut if_float16array);
        let mut if_rab_gsab_uint8array = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_rab_gsab_uint8array,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_rab_gsab_uint8array = rt::guard(&raw mut if_rab_gsab_uint8array);
        let mut if_rab_gsab_int8array = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_rab_gsab_int8array,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_rab_gsab_int8array = rt::guard(&raw mut if_rab_gsab_int8array);
        let mut if_rab_gsab_uint16array = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_rab_gsab_uint16array,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_rab_gsab_uint16array = rt::guard(&raw mut if_rab_gsab_uint16array);
        let mut if_rab_gsab_int16array = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_rab_gsab_int16array,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_rab_gsab_int16array = rt::guard(&raw mut if_rab_gsab_int16array);
        let mut if_rab_gsab_uint32array = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_rab_gsab_uint32array,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_rab_gsab_uint32array = rt::guard(&raw mut if_rab_gsab_uint32array);
        let mut if_rab_gsab_int32array = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_rab_gsab_int32array,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_rab_gsab_int32array = rt::guard(&raw mut if_rab_gsab_int32array);
        let mut if_rab_gsab_biguint64array = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_rab_gsab_biguint64array,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_rab_gsab_biguint64array = rt::guard(&raw mut if_rab_gsab_biguint64array);
        let mut if_rab_gsab_bigint64array = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_rab_gsab_bigint64array,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_rab_gsab_bigint64array = rt::guard(&raw mut if_rab_gsab_bigint64array);
        let mut if_rab_gsab_uint8_clampedarray = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_rab_gsab_uint8_clampedarray,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_rab_gsab_uint8_clampedarray = rt::guard(&raw mut if_rab_gsab_uint8_clampedarray);
        let mut if_rab_gsab_float32array = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_rab_gsab_float32array,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_rab_gsab_float32array = rt::guard(&raw mut if_rab_gsab_float32array);
        let mut if_rab_gsab_float64array = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_rab_gsab_float64array,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_rab_gsab_float64array = rt::guard(&raw mut if_rab_gsab_float64array);
        let mut if_rab_gsab_float16array = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_rab_gsab_float16array,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_rab_gsab_float16array = rt::guard(&raw mut if_rab_gsab_float16array);
        let mut elements_kind_labels: [*mut CodeAssemblerLabel; 24] = [
            &raw mut if_uint8array,
            &raw mut if_int8array,
            &raw mut if_uint16array,
            &raw mut if_int16array,
            &raw mut if_uint32array,
            &raw mut if_int32array,
            &raw mut if_biguint64array,
            &raw mut if_bigint64array,
            &raw mut if_uint8_clampedarray,
            &raw mut if_float32array,
            &raw mut if_float64array,
            &raw mut if_float16array,
            &raw mut if_rab_gsab_uint8array,
            &raw mut if_rab_gsab_int8array,
            &raw mut if_rab_gsab_uint16array,
            &raw mut if_rab_gsab_int16array,
            &raw mut if_rab_gsab_uint32array,
            &raw mut if_rab_gsab_int32array,
            &raw mut if_rab_gsab_biguint64array,
            &raw mut if_rab_gsab_bigint64array,
            &raw mut if_rab_gsab_uint8_clampedarray,
            &raw mut if_rab_gsab_float32array,
            &raw mut if_rab_gsab_float64array,
            &raw mut if_rab_gsab_float16array,
        ];
        CodeAssembler::Switch(
            &raw mut (*this).base.base_CodeAssembler,
            elements_kind.to_Node_ptr(),
            &raw mut if_unknown_type,
            &raw mut elements_kinds as *const i32,
            &raw mut elements_kind_labels as *mut *mut CodeAssemblerLabel,
            size_of::<[i8; 24]>(),
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_uint8array);
        __Cr_function_fn_aa4f5::call(
            case_function,
            UINT8_ELEMENTS,
            size_of::<u8>() as i32,
            Context::UINT8_ARRAY_FUN_INDEX as i32,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut next);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_int8array);
        __Cr_function_fn_aa4f5::call(
            case_function,
            INT8_ELEMENTS,
            size_of::<i8>() as i32,
            Context::INT8_ARRAY_FUN_INDEX as i32,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut next);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_uint16array);
        __Cr_function_fn_aa4f5::call(
            case_function,
            UINT16_ELEMENTS,
            size_of::<u16>() as i32,
            Context::UINT16_ARRAY_FUN_INDEX as i32,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut next);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_int16array);
        __Cr_function_fn_aa4f5::call(
            case_function,
            INT16_ELEMENTS,
            size_of::<i16>() as i32,
            Context::INT16_ARRAY_FUN_INDEX as i32,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut next);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_uint32array);
        __Cr_function_fn_aa4f5::call(
            case_function,
            UINT32_ELEMENTS,
            size_of::<u32>() as i32,
            Context::UINT32_ARRAY_FUN_INDEX as i32,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut next);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_int32array);
        __Cr_function_fn_aa4f5::call(
            case_function,
            INT32_ELEMENTS,
            size_of::<i32>() as i32,
            Context::INT32_ARRAY_FUN_INDEX as i32,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut next);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_biguint64array);
        __Cr_function_fn_aa4f5::call(
            case_function,
            BIGUINT64_ELEMENTS,
            size_of::<usize>() as i32,
            Context::BIGUINT64_ARRAY_FUN_INDEX as i32,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut next);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_bigint64array);
        __Cr_function_fn_aa4f5::call(
            case_function,
            BIGINT64_ELEMENTS,
            size_of::<isize>() as i32,
            Context::BIGINT64_ARRAY_FUN_INDEX as i32,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut next);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_uint8_clampedarray);
        __Cr_function_fn_aa4f5::call(
            case_function,
            UINT8_CLAMPED_ELEMENTS,
            size_of::<u8>() as i32,
            Context::UINT8_CLAMPED_ARRAY_FUN_INDEX as i32,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut next);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_float32array);
        __Cr_function_fn_aa4f5::call(
            case_function,
            FLOAT32_ELEMENTS,
            size_of::<f32>() as i32,
            Context::FLOAT32_ARRAY_FUN_INDEX as i32,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut next);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_float64array);
        __Cr_function_fn_aa4f5::call(
            case_function,
            FLOAT64_ELEMENTS,
            size_of::<f64>() as i32,
            Context::FLOAT64_ARRAY_FUN_INDEX as i32,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut next);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_float16array);
        __Cr_function_fn_aa4f5::call(
            case_function,
            FLOAT16_ELEMENTS,
            size_of::<u16>() as i32,
            Context::FLOAT16_ARRAY_FUN_INDEX as i32,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut next);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_rab_gsab_uint8array);
        __Cr_function_fn_aa4f5::call(
            case_function,
            RAB_GSAB_UINT8_ELEMENTS,
            size_of::<u8>() as i32,
            Context::UINT8_ARRAY_FUN_INDEX as i32,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut next);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_rab_gsab_int8array);
        __Cr_function_fn_aa4f5::call(
            case_function,
            RAB_GSAB_INT8_ELEMENTS,
            size_of::<i8>() as i32,
            Context::INT8_ARRAY_FUN_INDEX as i32,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut next);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_rab_gsab_uint16array);
        __Cr_function_fn_aa4f5::call(
            case_function,
            RAB_GSAB_UINT16_ELEMENTS,
            size_of::<u16>() as i32,
            Context::UINT16_ARRAY_FUN_INDEX as i32,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut next);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_rab_gsab_int16array);
        __Cr_function_fn_aa4f5::call(
            case_function,
            RAB_GSAB_INT16_ELEMENTS,
            size_of::<i16>() as i32,
            Context::INT16_ARRAY_FUN_INDEX as i32,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut next);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_rab_gsab_uint32array);
        __Cr_function_fn_aa4f5::call(
            case_function,
            RAB_GSAB_UINT32_ELEMENTS,
            size_of::<u32>() as i32,
            Context::UINT32_ARRAY_FUN_INDEX as i32,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut next);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_rab_gsab_int32array);
        __Cr_function_fn_aa4f5::call(
            case_function,
            RAB_GSAB_INT32_ELEMENTS,
            size_of::<i32>() as i32,
            Context::INT32_ARRAY_FUN_INDEX as i32,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut next);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_rab_gsab_biguint64array);
        __Cr_function_fn_aa4f5::call(
            case_function,
            RAB_GSAB_BIGUINT64_ELEMENTS,
            size_of::<usize>() as i32,
            Context::BIGUINT64_ARRAY_FUN_INDEX as i32,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut next);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_rab_gsab_bigint64array);
        __Cr_function_fn_aa4f5::call(
            case_function,
            RAB_GSAB_BIGINT64_ELEMENTS,
            size_of::<isize>() as i32,
            Context::BIGINT64_ARRAY_FUN_INDEX as i32,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut next);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_rab_gsab_uint8_clampedarray);
        __Cr_function_fn_aa4f5::call(
            case_function,
            RAB_GSAB_UINT8_CLAMPED_ELEMENTS,
            size_of::<u8>() as i32,
            Context::UINT8_CLAMPED_ARRAY_FUN_INDEX as i32,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut next);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_rab_gsab_float32array);
        __Cr_function_fn_aa4f5::call(
            case_function,
            RAB_GSAB_FLOAT32_ELEMENTS,
            size_of::<f32>() as i32,
            Context::FLOAT32_ARRAY_FUN_INDEX as i32,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut next);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_rab_gsab_float64array);
        __Cr_function_fn_aa4f5::call(
            case_function,
            RAB_GSAB_FLOAT64_ELEMENTS,
            size_of::<f64>() as i32,
            Context::FLOAT64_ARRAY_FUN_INDEX as i32,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut next);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_rab_gsab_float16array);
        __Cr_function_fn_aa4f5::call(
            case_function,
            RAB_GSAB_FLOAT16_ELEMENTS,
            size_of::<u16>() as i32,
            Context::FLOAT16_ARRAY_FUN_INDEX as i32,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut next);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_unknown_type);
        CodeAssembler::Unreachable(&raw mut (*this).base.base_CodeAssembler);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut next);
    }

    pub unsafe fn SetJSTypedArrayOnHeapDataPtr(
        this: *mut Self,
        holder: TNode_JSTypedArray,
        base: TNode_ByteArray,
        mut offset: TNode_UintPtrT,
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
            TNode_WordT::new_IntPtrT(CodeAssembler::BitcastTaggedToWord(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_Object::new_ByteArray(base),
            )),
        );
        let compressed_base = CodeStubAssembler::TruncateIntPtrToInt32(this as *mut CodeStubAssembler, full_base);
        // TODO(v8:9706): Add a way to directly use kRootRegister value.
        let ptr_compr_cage_base = CodeAssembler::IntPtrSub_TNode_IntPtrT(
            &raw mut (*this).base.base_CodeAssembler,
            full_base,
            CodeAssembler::Signed(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_WordT::new_UintPtrT(CodeAssembler::ChangeUint32ToWord(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_Word32T::new_Int32T(compressed_base),
                )),
            ),
        );
        offset = CodeAssembler::Unsigned(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::IntPtrAdd(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_WordT::new_UintPtrT(offset),
                TNode_WordT::new_IntPtrT(ptr_compr_cage_base),
            ),
        );
        TorqueGeneratedExportedMacrosAssembler::StoreJSTypedArrayBasePointer(
            &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
            holder,
            TNode_Union_ByteArray_Smi::new_ByteArray(base),
        );
        CodeStubAssembler::StoreJSTypedArrayExternalPointerPtr(
            this as *mut CodeStubAssembler,
            holder,
            CodeAssembler::ReinterpretCast_RawPtrT(&raw mut (*this).base.base_CodeAssembler, offset.to_Node_ptr()),
        );
    }

    pub unsafe fn SetJSTypedArrayOffHeapDataPtr(
        this: *mut Self,
        holder: TNode_JSTypedArray,
        mut base: TNode_RawPtrT,
        offset: TNode_UintPtrT,
    ) {
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier_Smi(
            this as *mut CodeStubAssembler,
            TNode_HeapObject::new_JSTypedArray(holder),
            offset_of!(JSTypedArray, base_pointer_) as i32,
            CodeAssembler::SmiConstant(&raw mut (*this).base.base_CodeAssembler, 0),
        );
        base = CodeAssembler::RawPtrAdd(
            &raw mut (*this).base.base_CodeAssembler,
            base,
            CodeAssembler::Signed(&raw mut (*this).base.base_CodeAssembler, TNode_WordT::new_UintPtrT(offset)),
        );
        CodeStubAssembler::StoreJSTypedArrayExternalPointerPtr(this as *mut CodeStubAssembler, holder, base);
    }

    pub unsafe fn StoreJSTypedArrayElementFromNumeric(
        this: *mut Self,
        context: TNode_Context,
        typed_array: TNode_JSTypedArray,
        index: TNode_UintPtrT,
        value: TNode_Numeric,
        elements_kind: ElementsKind,
    ) {
        let data_ptr = CodeStubAssembler::LoadJSTypedArrayDataPtr(this as *mut CodeStubAssembler, typed_array);
        match elements_kind {
            UINT8_ELEMENTS | UINT8_CLAMPED_ELEMENTS | INT8_ELEMENTS | UINT16_ELEMENTS | INT16_ELEMENTS => {
                CodeStubAssembler::StoreElement_UintPtrT_Int32T(
                    this as *mut CodeStubAssembler,
                    data_ptr,
                    elements_kind,
                    index,
                    CodeStubAssembler::SmiToInt32(
                        this as *mut CodeStubAssembler,
                        CodeAssembler_CheckedNode_Numeric_1::to_TNode_Smi_Smi(&mut CodeAssembler::Cast_Numeric(
                            &raw mut (*this).base.base_CodeAssembler,
                            value,
                            rt::EMPTY.as_ptr(),
                        )),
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
                        TNode_Object::new_Numeric(value),
                    ),
                );
            }
            FLOAT16_ELEMENTS => {
                CodeStubAssembler::StoreElement_UintPtrT_Float16RawBitsT(
                    this as *mut CodeStubAssembler,
                    data_ptr,
                    elements_kind,
                    index,
                    CodeStubAssembler::TruncateFloat64ToFloat16(
                        this as *mut CodeStubAssembler,
                        CodeStubAssembler::LoadHeapNumberValue(
                            this as *mut CodeStubAssembler,
                            CodeAssembler_CheckedNode_Numeric_1::to_TNode_HeapObject_HeapObject(
                                &mut CodeAssembler::Cast_Numeric(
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
                CodeStubAssembler::StoreElement_UintPtrT_Float32T(
                    this as *mut CodeStubAssembler,
                    data_ptr,
                    elements_kind,
                    index,
                    CodeAssembler::TruncateFloat64ToFloat32(
                        &raw mut (*this).base.base_CodeAssembler,
                        CodeStubAssembler::LoadHeapNumberValue(
                            this as *mut CodeStubAssembler,
                            CodeAssembler_CheckedNode_Numeric_1::to_TNode_HeapObject_HeapObject(
                                &mut CodeAssembler::Cast_Numeric(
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
                CodeStubAssembler::StoreElement_UintPtrT_Float64T(
                    this as *mut CodeStubAssembler,
                    data_ptr,
                    elements_kind,
                    index,
                    CodeStubAssembler::LoadHeapNumberValue(
                        this as *mut CodeStubAssembler,
                        CodeAssembler_CheckedNode_Numeric_1::to_TNode_HeapObject_HeapObject(
                            &mut CodeAssembler::Cast_Numeric(
                                &raw mut (*this).base.base_CodeAssembler,
                                value,
                                rt::EMPTY.as_ptr(),
                            ),
                        ),
                    ),
                );
            }
            BIGUINT64_ELEMENTS | BIGINT64_ELEMENTS => {
                CodeStubAssembler::StoreElement_UintPtrT_BigInt(
                    this as *mut CodeStubAssembler,
                    data_ptr,
                    elements_kind,
                    index,
                    CodeAssembler::UncheckedCast_BigInt_Numeric(&raw mut (*this).base.base_CodeAssembler, value),
                );
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
    }

    pub unsafe fn StoreJSTypedArrayElementFromPreparedValue_BigInt(
        this: *mut Self,
        context: TNode_Context,
        typed_array: TNode_JSTypedArray,
        index: TNode_UintPtrT,
        prepared_value: TNode_BigInt,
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
            optional_TNode_Int32T::new_TNode_Int32T_0(CodeAssembler::Int32Constant(
                &raw mut (*this).base.base_CodeAssembler,
                elements_kind as i32,
            )),
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::UintPtrGreaterThanOrEqual(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_WordT::new_UintPtrT(index),
                TNode_WordT::new_UintPtrT(length),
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

    pub unsafe fn StoreJSTypedArrayElementFromPreparedValue_Float16RawBitsT(
        this: *mut Self,
        context: TNode_Context,
        typed_array: TNode_JSTypedArray,
        index: TNode_UintPtrT,
        prepared_value: TNode_Float16RawBitsT,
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
            optional_TNode_Int32T::new_TNode_Int32T_0(CodeAssembler::Int32Constant(
                &raw mut (*this).base.base_CodeAssembler,
                elements_kind as i32,
            )),
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::UintPtrGreaterThanOrEqual(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_WordT::new_UintPtrT(index),
                TNode_WordT::new_UintPtrT(length),
            )),
            if_detached_or_immutable_or_out_of_bounds,
            goto_hint::kNone,
        );
        let data_ptr = CodeStubAssembler::LoadJSTypedArrayDataPtr(this as *mut CodeStubAssembler, typed_array);
        CodeStubAssembler::StoreElement_UintPtrT_Float16RawBitsT(
            this as *mut CodeStubAssembler,
            data_ptr,
            elements_kind,
            index,
            prepared_value,
        );
    }

    pub unsafe fn StoreJSTypedArrayElementFromPreparedValue_Float32T(
        this: *mut Self,
        context: TNode_Context,
        typed_array: TNode_JSTypedArray,
        index: TNode_UintPtrT,
        prepared_value: TNode_Float32T,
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
            optional_TNode_Int32T::new_TNode_Int32T_0(CodeAssembler::Int32Constant(
                &raw mut (*this).base.base_CodeAssembler,
                elements_kind as i32,
            )),
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::UintPtrGreaterThanOrEqual(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_WordT::new_UintPtrT(index),
                TNode_WordT::new_UintPtrT(length),
            )),
            if_detached_or_immutable_or_out_of_bounds,
            goto_hint::kNone,
        );
        let data_ptr = CodeStubAssembler::LoadJSTypedArrayDataPtr(this as *mut CodeStubAssembler, typed_array);
        CodeStubAssembler::StoreElement_UintPtrT_Float32T(
            this as *mut CodeStubAssembler,
            data_ptr,
            elements_kind,
            index,
            prepared_value,
        );
    }

    pub unsafe fn StoreJSTypedArrayElementFromPreparedValue_Float64T(
        this: *mut Self,
        context: TNode_Context,
        typed_array: TNode_JSTypedArray,
        index: TNode_UintPtrT,
        prepared_value: TNode_Float64T,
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
            optional_TNode_Int32T::new_TNode_Int32T_0(CodeAssembler::Int32Constant(
                &raw mut (*this).base.base_CodeAssembler,
                elements_kind as i32,
            )),
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::UintPtrGreaterThanOrEqual(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_WordT::new_UintPtrT(index),
                TNode_WordT::new_UintPtrT(length),
            )),
            if_detached_or_immutable_or_out_of_bounds,
            goto_hint::kNone,
        );
        let data_ptr = CodeStubAssembler::LoadJSTypedArrayDataPtr(this as *mut CodeStubAssembler, typed_array);
        CodeStubAssembler::StoreElement_UintPtrT_Float64T(
            this as *mut CodeStubAssembler,
            data_ptr,
            elements_kind,
            index,
            prepared_value,
        );
    }

    pub unsafe fn StoreJSTypedArrayElementFromPreparedValue_Word32T(
        this: *mut Self,
        context: TNode_Context,
        typed_array: TNode_JSTypedArray,
        index: TNode_UintPtrT,
        prepared_value: TNode_Word32T,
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
            optional_TNode_Int32T::new_TNode_Int32T_0(CodeAssembler::Int32Constant(
                &raw mut (*this).base.base_CodeAssembler,
                elements_kind as i32,
            )),
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::UintPtrGreaterThanOrEqual(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_WordT::new_UintPtrT(index),
                TNode_WordT::new_UintPtrT(length),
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
        context: TNode_Context,
        typed_array: TNode_JSTypedArray,
        index: TNode_UintPtrT,
        value: TNode_Object,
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
                Self::StoreJSTypedArrayElementFromPreparedValue_Float16RawBitsT(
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
                Self::StoreJSTypedArrayElementFromPreparedValue_Float32T(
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
                Self::StoreJSTypedArrayElementFromPreparedValue_Float64T(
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
    pub unsafe fn TypedArrayPrototypeToStringTag(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(TypedArrayPrototypeToStringTagAssembler);
        TypedArrayPrototypeToStringTagAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"TypedArrayPrototypeToStringTag".as_ptr(),
            c"../../src/builtins/builtins-typed-array-gen.cc".as_ptr(),
            648,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::TypedArrayPrototypeToStringTag);
        TypedArrayPrototypeToStringTagAssembler::GenerateTypedArrayPrototypeToStringTagImpl(&raw mut assembler);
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
        let mut if_receiverisheapobject = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_receiverisheapobject,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_receiverisheapobject = rt::guard(&raw mut if_receiverisheapobject);
        let mut return_undefined = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut return_undefined,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _return_undefined = rt::guard(&raw mut return_undefined);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                &raw mut (*this).base.base,
                TNode_MaybeObject::new_Object(receiver),
            )),
            &raw mut return_undefined,
            &raw mut if_receiverisheapobject,
            branch_hint::kNone,
        );
        // Dispatch on the elements kind, offset by
        // FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND.
        let kTypedElementsKindCount = (LAST_RAB_GSAB_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32
            - FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32
            + 1) as usize;
        let mut return_uint8array = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut return_uint8array,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _return_uint8array = rt::guard(&raw mut return_uint8array);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut return_uint8array);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_Object::new_String_(CodeAssembler::StringConstant(
                &raw mut (*this).base.base.base_CodeAssembler,
                c"Uint8Array".as_ptr(),
            )),
        );
        let mut return_int8array = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut return_int8array,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _return_int8array = rt::guard(&raw mut return_int8array);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut return_int8array);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_Object::new_String_(CodeAssembler::StringConstant(
                &raw mut (*this).base.base.base_CodeAssembler,
                c"Int8Array".as_ptr(),
            )),
        );
        let mut return_uint16array = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut return_uint16array,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _return_uint16array = rt::guard(&raw mut return_uint16array);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut return_uint16array);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_Object::new_String_(CodeAssembler::StringConstant(
                &raw mut (*this).base.base.base_CodeAssembler,
                c"Uint16Array".as_ptr(),
            )),
        );
        let mut return_int16array = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut return_int16array,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _return_int16array = rt::guard(&raw mut return_int16array);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut return_int16array);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_Object::new_String_(CodeAssembler::StringConstant(
                &raw mut (*this).base.base.base_CodeAssembler,
                c"Int16Array".as_ptr(),
            )),
        );
        let mut return_uint32array = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut return_uint32array,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _return_uint32array = rt::guard(&raw mut return_uint32array);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut return_uint32array);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_Object::new_String_(CodeAssembler::StringConstant(
                &raw mut (*this).base.base.base_CodeAssembler,
                c"Uint32Array".as_ptr(),
            )),
        );
        let mut return_int32array = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut return_int32array,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _return_int32array = rt::guard(&raw mut return_int32array);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut return_int32array);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_Object::new_String_(CodeAssembler::StringConstant(
                &raw mut (*this).base.base.base_CodeAssembler,
                c"Int32Array".as_ptr(),
            )),
        );
        let mut return_biguint64array = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut return_biguint64array,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _return_biguint64array = rt::guard(&raw mut return_biguint64array);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut return_biguint64array);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_Object::new_String_(CodeAssembler::StringConstant(
                &raw mut (*this).base.base.base_CodeAssembler,
                c"BigUint64Array".as_ptr(),
            )),
        );
        let mut return_bigint64array = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut return_bigint64array,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _return_bigint64array = rt::guard(&raw mut return_bigint64array);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut return_bigint64array);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_Object::new_String_(CodeAssembler::StringConstant(
                &raw mut (*this).base.base.base_CodeAssembler,
                c"BigInt64Array".as_ptr(),
            )),
        );
        let mut return_uint8_clampedarray = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut return_uint8_clampedarray,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _return_uint8_clampedarray = rt::guard(&raw mut return_uint8_clampedarray);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut return_uint8_clampedarray);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_Object::new_String_(CodeAssembler::StringConstant(
                &raw mut (*this).base.base.base_CodeAssembler,
                c"Uint8ClampedArray".as_ptr(),
            )),
        );
        let mut return_float32array = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut return_float32array,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _return_float32array = rt::guard(&raw mut return_float32array);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut return_float32array);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_Object::new_String_(CodeAssembler::StringConstant(
                &raw mut (*this).base.base.base_CodeAssembler,
                c"Float32Array".as_ptr(),
            )),
        );
        let mut return_float64array = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut return_float64array,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _return_float64array = rt::guard(&raw mut return_float64array);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut return_float64array);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_Object::new_String_(CodeAssembler::StringConstant(
                &raw mut (*this).base.base.base_CodeAssembler,
                c"Float64Array".as_ptr(),
            )),
        );
        let mut return_float16array = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut return_float16array,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _return_float16array = rt::guard(&raw mut return_float16array);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut return_float16array);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_Object::new_String_(CodeAssembler::StringConstant(
                &raw mut (*this).base.base.base_CodeAssembler,
                c"Float16Array".as_ptr(),
            )),
        );
        // clang-format off
        let mut elements_kind_labels: [*mut CodeAssemblerLabel; 24] = [
            &raw mut return_uint8array,
            &raw mut return_int8array,
            &raw mut return_uint16array,
            &raw mut return_int16array,
            &raw mut return_uint32array,
            &raw mut return_int32array,
            &raw mut return_biguint64array,
            &raw mut return_bigint64array,
            &raw mut return_uint8_clampedarray,
            &raw mut return_float32array,
            &raw mut return_float64array,
            &raw mut return_float16array,
            &raw mut return_uint8array,
            &raw mut return_int8array,
            &raw mut return_uint16array,
            &raw mut return_int16array,
            &raw mut return_uint32array,
            &raw mut return_int32array,
            &raw mut return_biguint64array,
            &raw mut return_bigint64array,
            &raw mut return_uint8_clampedarray,
            &raw mut return_float32array,
            &raw mut return_float64array,
            &raw mut return_float16array,
        ];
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
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut if_receiverisheapobject);
        let receiver_heap_object =
            CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_Object(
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
            &raw mut return_undefined,
            &raw mut elements_kinds as *const i32,
            &raw mut elements_kind_labels as *mut *mut CodeAssemblerLabel,
            kTypedElementsKindCount,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut return_undefined);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_Object::new_ReadOnly_Undefined(CodeStubAssembler::UndefinedConstant(&raw mut (*this).base.base)),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Builtin_TypedArrayPrototypeToStringTag_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        TypedArrayBuiltinsAssembler::ctor(this as *mut TypedArrayBuiltinsAssembler, state);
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
    pub unsafe fn IsTrackArrayBufferViewsEnabled(this: *mut Self) -> TNode_BoolT {
        CodeStubAssembler::LoadRuntimeFlag(
            this as *mut CodeStubAssembler,
            ExternalReference::address_of_track_array_buffer_views_flag(),
        )
    }
}
