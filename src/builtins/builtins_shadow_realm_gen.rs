// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-shadow-realm-gen.cc

use crate::builtin_definitions::builtin;
use crate::gen_::torque_generated::exported_macros_assembler::TorqueGeneratedExportedMacrosAssembler;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::source_location::source_location;
use crate::src::builtins::builtins::Generate;
use crate::src::builtins::builtins_descriptors::{
    Builtin_ShadowRealmImportValueFulfilled_InterfaceDescriptor,
    Builtin_ShadowRealmImportValueFulfilled_InterfaceDescriptor_ParameterIndices,
    Builtin_ShadowRealmImportValueRejected_InterfaceDescriptor,
    Builtin_ShadowRealmImportValueRejected_InterfaceDescriptor_ParameterIndices,
    Builtin_ShadowRealmPrototypeImportValue_InterfaceDescriptor,
    Builtin_ShadowRealmPrototypeImportValue_InterfaceDescriptor_ParameterIndices,
};
use crate::src::builtins::copies::lib::__functional::function::__Cr_function_fn_dc6de;
use crate::src::builtins::copies::lib::__optional::optional::{
    optional_TNode_FixedArray, optional_TNode_HeapObject, optional_TNode_Map, optional_TNode_NativeContext,
};
use crate::src::builtins::copies::lib::source_location::{
    __Cr_source_location___impl_value_20900, __Cr_source_location___impl_value_3280d,
    __Cr_source_location___impl_value_37ec9, __Cr_source_location___impl_value_47d3b,
    __Cr_source_location___impl_value_566f9, __Cr_source_location___impl_value_56acb,
    __Cr_source_location___impl_value_57d0c, __Cr_source_location___impl_value_5e72c,
    __Cr_source_location___impl_value_6301b, __Cr_source_location___impl_value_7f23f,
    __Cr_source_location___impl_value_87bcc, __Cr_source_location___impl_value_8e050,
    __Cr_source_location___impl_value_cdf5e, __Cr_source_location___impl_value_ce06c,
    __Cr_source_location___impl_value_f9b17, __Cr_source_location___impl_value_fa73a,
};
use crate::src::builtins::copies::src::base::flags::Flags_AllocationFlag_u8;
use crate::src::builtins::copies::src::codegen::tnode::{
    TNode_DescriptorArray, TNode_JSWrappedFunction, TNode_Name, TNode_NativeContext,
};
use crate::src::builtins::copies::src::compiler::code_assembler::{
    CodeAssembler_CheckedNode_FixedArrayBase_1, CodeAssembler_CheckedNode_JSAny_1, CodeAssembler_CheckedNode_Object_1,
    CodeAssembler_CheckedNode_b693,
};
use crate::src::codegen::code_stub_assembler::{
    CodeStubArguments, CodeStubAssembler, code_stub_assembler_allocation_flag, code_stub_assembler_index_advance_mode,
};
use crate::src::codegen::interface_descriptors::{
    CallTrampolineDescriptor, CallTrampolineDescriptor_ParameterIndices, ShadowRealmGetWrappedValueDescriptor,
    ShadowRealmGetWrappedValueDescriptor_ParameterIndices,
};
use crate::src::codegen::tnode::{
    TNode_0ae0, TNode_Context, TNode_FixedArray, TNode_HeapObject, TNode_Int32T, TNode_IntPtrT, TNode_IntegralT,
    TNode_JSAny, TNode_JSFunction, TNode_JSObject, TNode_MaybeObject, TNode_Object, TNode_String_, TNode_Word32T,
    TNode_WordT,
};
use crate::src::common::globals::{branch_hint, goto_hint, int31_t};
use crate::src::common::message_template::{MessageTemplate, message_template};
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerLabel, CodeAssemblerState, ScopedExceptionHandler, TypedCodeAssemblerVariable_Object,
    check_bounds,
};
use crate::src::copies::lib::__optional::optional::optional_TNode_Object;
use crate::src::objects::contexts::Context;
use crate::src::objects::elements_kind::PACKED_ELEMENTS;
use crate::src::objects::instance_type::JS_SHADOW_REALM_TYPE;
use crate::src::objects::js_function::{JSFunction, JSFunctionOrBoundFunctionOrWrappedFunction, JSWrappedFunction};
use crate::src::objects::js_shadow_realm::JSShadowRealm;
use crate::src::objects::objects::UPDATE_WRITE_BARRIER;
use crate::src::roots::roots::root_index;
use crate::src::runtime::runtime::Runtime;
use std::mem::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShadowRealmBuiltinsAssembler {
    pub base: CodeStubAssembler,
}

impl ShadowRealmBuiltinsAssembler {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }
}

pub type ShadowRealmBuiltinsAssembler_ImportValueFulfilledFunctionContextSlot = u32;
impl ShadowRealmBuiltinsAssembler {
    pub const kEvalContextSlot: ShadowRealmBuiltinsAssembler_ImportValueFulfilledFunctionContextSlot =
        Context::MIN_CONTEXT_SLOTS;
    pub const kSpecifierSlot: ShadowRealmBuiltinsAssembler_ImportValueFulfilledFunctionContextSlot = 3;
    pub const kExportNameSlot: ShadowRealmBuiltinsAssembler_ImportValueFulfilledFunctionContextSlot = 4;
    pub const kContextLength: ShadowRealmBuiltinsAssembler_ImportValueFulfilledFunctionContextSlot = 5;

    pub unsafe fn AllocateJSWrappedFunction(
        this: *mut Self,
        context: TNode_Context,
        target: TNode_Object,
    ) -> TNode_JSObject {
        let native_context = CodeStubAssembler::LoadNativeContext(this as *mut CodeStubAssembler, context);
        let map = CodeAssembler_CheckedNode_Object_1::to_TNode_Map_Map(&mut CodeAssembler::Cast_Object(
            &raw mut (*this).base.base_CodeAssembler,
            TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                TNode_Context::new_NativeContext(native_context),
                Context::WRAPPED_FUNCTION_MAP_INDEX as i32,
            ),
            rt::EMPTY.as_ptr(),
        ));
        let wrapped = CodeStubAssembler::AllocateJSObjectFromMap(
            this as *mut CodeStubAssembler,
            map,
            optional_TNode_HeapObject::new_nullopt_t(nullopt),
            optional_TNode_FixedArray::new_nullopt_t(nullopt),
            Flags_AllocationFlag_u8::new_AllocationFlag(code_stub_assembler_allocation_flag::kNone),
            CodeStubAssembler::kNoSlackTracking,
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier_Object(
            this as *mut CodeStubAssembler,
            TNode_HeapObject::new_JSObject(wrapped),
            offset_of!(JSWrappedFunction, wrapped_target_function_) as i32,
            target,
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier_Context(
            this as *mut CodeStubAssembler,
            TNode_HeapObject::new_JSObject(wrapped),
            offset_of!(JSWrappedFunction, context_) as i32,
            context,
        );
        wrapped
    }

    pub unsafe fn CreateImportValueFulfilledFunctionContext(
        this: *mut Self,
        caller_context: TNode_NativeContext,
        eval_context: TNode_NativeContext,
        specifier: TNode_String_,
        export_name: TNode_String_,
    ) -> TNode_Context {
        let context = TorqueGeneratedExportedMacrosAssembler::AllocateSyntheticFunctionContext(
            &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
            caller_context,
            int31_t::new(Self::kContextLength as i32),
        );
        CodeStubAssembler::StoreContextElementNoWriteBarrier(
            this as *mut CodeStubAssembler,
            context,
            Self::kEvalContextSlot as i32,
            TNode_Object::new_NativeContext(eval_context),
        );
        CodeStubAssembler::StoreContextElementNoWriteBarrier(
            this as *mut CodeStubAssembler,
            context,
            Self::kSpecifierSlot as i32,
            TNode_Object::new_String_(specifier),
        );
        CodeStubAssembler::StoreContextElementNoWriteBarrier(
            this as *mut CodeStubAssembler,
            context,
            Self::kExportNameSlot as i32,
            TNode_Object::new_String_(export_name),
        );
        context
    }

    pub unsafe fn AllocateImportValueFulfilledFunction(
        this: *mut Self,
        caller_context: TNode_NativeContext,
        eval_context: TNode_NativeContext,
        specifier: TNode_String_,
        export_name: TNode_String_,
    ) -> TNode_JSFunction {
        let function_context =
            Self::CreateImportValueFulfilledFunctionContext(this, caller_context, eval_context, specifier, export_name);
        CodeStubAssembler::AllocateRootFunctionWithContext_RootIndex(
            this as *mut CodeStubAssembler,
            root_index::kShadowRealmImportValueFulfilledSharedFun,
            function_context,
            optional_TNode_NativeContext::new(),
        )
    }

    pub unsafe fn CheckAccessor(
        this: *mut Self,
        array: TNode_DescriptorArray,
        index: TNode_IntPtrT,
        name: TNode_Name,
        bailout: *mut CodeAssemblerLabel,
    ) {
        let key =
            CodeStubAssembler::LoadKeyByDescriptorEntry_TNode_IntPtrT(this as *mut CodeStubAssembler, array, index);
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode_0ae0::new_Name(key),
                TNode_0ae0::new_Name(name),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_3280d.p() }),
            )),
            bailout,
            goto_hint::kNone,
        );
        let value =
            CodeStubAssembler::LoadValueByDescriptorEntry_TNode_IntPtrT(this as *mut CodeStubAssembler, array, index);
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(TorqueGeneratedExportedMacrosAssembler::IsAccessorInfo(
                &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_Object(
                    &raw mut (*this).base.base_CodeAssembler,
                    value,
                    rt::EMPTY.as_ptr(),
                )),
            )),
            bailout,
            goto_hint::kNone,
        );
    }

    pub unsafe fn ShadowRealmThrow(
        this: *mut Self,
        context: TNode_Context,
        fallback_message: MessageTemplate,
        exception: TNode_Object,
    ) {
        let template_index = CodeAssembler::SmiConstant(&raw mut (*this).base.base_CodeAssembler, fallback_message);
        CodeAssembler::CallRuntime_Object_TNode_Smi_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            Runtime::kShadowRealmThrow,
            TNode_Object::new_Context(context),
            template_index,
            exception,
        );
        CodeAssembler::Unreachable(&raw mut (*this).base.base_CodeAssembler);
    }
}

impl Generate {
    pub unsafe fn ShadowRealmGetWrappedValue(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(ShadowRealmGetWrappedValueAssembler);
        ShadowRealmGetWrappedValueAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ShadowRealmGetWrappedValue".as_ptr(),
            c"../../src/builtins/builtins-shadow-realm-gen.cc".as_ptr(),
            110,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::ShadowRealmGetWrappedValue);
        ShadowRealmGetWrappedValueAssembler::GenerateShadowRealmGetWrappedValueImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShadowRealmGetWrappedValueAssembler {
    pub base: ShadowRealmBuiltinsAssembler,
}

impl rt::Destroy for ShadowRealmGetWrappedValueAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ShadowRealmGetWrappedValueAssembler) {
        ShadowRealmGetWrappedValueAssembler::dtor(this)
    }
}

impl ShadowRealmGetWrappedValueAssembler {
    pub unsafe fn GenerateShadowRealmGetWrappedValueImpl(this: *mut Self) {
        let context = Self::Parameter_Context(
            this,
            ShadowRealmGetWrappedValueDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_6301b.p() }),
        );
        let creation_context = Self::Parameter_Context(
            this,
            ShadowRealmGetWrappedValueDescriptor::kCreationContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_87bcc.p() }),
        );
        let target_context = Self::Parameter_Context(
            this,
            ShadowRealmGetWrappedValueDescriptor::kTargetContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_57d0c.p() }),
        );
        let value = Self::Parameter_Object(
            this,
            ShadowRealmGetWrappedValueDescriptor::kValue,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_7f23f.p() }),
        );
        let mut if_primitive = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_primitive,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_primitive = rt::guard(&raw mut if_primitive);
        let mut if_callable = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_callable,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_callable = rt::guard(&raw mut if_callable);
        let mut unwrap = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut unwrap,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _unwrap = rt::guard(&raw mut unwrap);
        let mut wrap = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut wrap,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _wrap = rt::guard(&raw mut wrap);
        let mut slow_wrap = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut slow_wrap,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _slow_wrap = rt::guard(&raw mut slow_wrap);
        let mut bailout = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut bailout,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _bailout = rt::guard(&raw mut bailout);
        // 2. Return value.
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                &raw mut (*this).base.base,
                TNode_MaybeObject::new_Object(value),
            )),
            &raw mut if_primitive,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::JSAnyIsNotPrimitive(
                &raw mut (*this).base.base,
                CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_Object(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    value,
                    rt::EMPTY.as_ptr(),
                )),
            )),
            &raw mut if_primitive,
            goto_hint::kNone,
        );
        // 1. If Type(value) is Object, then
        // 1a. If IsCallable(value) is false, throw a TypeError exception.
        // 1b. Return ? WrappedFunctionCreate(callerRealm, value).
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsCallable(
                &raw mut (*this).base.base,
                CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_Object(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    value,
                    rt::EMPTY.as_ptr(),
                )),
            )),
            &raw mut if_callable,
            &raw mut bailout,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut if_primitive);
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base.base_CodeAssembler, value);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut if_callable);
        let mut target = rt::room!(TypedCodeAssemblerVariable_Object);
        TypedCodeAssemblerVariable_Object::ctor(&raw mut target, &raw mut (*this).base.base.base_CodeAssembler);
        let _target = rt::guard(&raw mut target);
        TypedCodeAssemblerVariable_Object::op_assign(&raw mut target, value);
        // WrappedFunctionCreate
        // https://tc39.es/proposal-shadowrealm/#sec-wrappedfunctioncreate
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsJSWrappedFunction(
                &raw mut (*this).base.base,
                CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_Object(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    value,
                    rt::EMPTY.as_ptr(),
                )),
            )),
            &raw mut unwrap,
            &raw mut wrap,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut unwrap);
        // The intermediate wrapped functions are not user-visible. And calling a
        // wrapped function won't cause a side effect in the creation realm.
        // Unwrap here to avoid nested unwrapping at the call site.
        let target_wrapped_function = CodeAssembler_CheckedNode_Object_1::to_TNode_JSWrappedFunction_JSWrappedFunction(
            &mut CodeAssembler::Cast_Object(&raw mut (*this).base.base.base_CodeAssembler, value, rt::EMPTY.as_ptr()),
        );
        TypedCodeAssemblerVariable_Object::op_assign(
            &raw mut target,
            CodeStubAssembler::LoadObjectField(
                &raw mut (*this).base.base,
                TNode_HeapObject::new_JSWrappedFunction(target_wrapped_function),
                offset_of!(JSWrappedFunction, wrapped_target_function_) as i32,
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, &raw mut wrap);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut wrap);
        // Disallow wrapping of slow-mode functions. We need to figure out
        // whether the length and name property are in the original state.
        let map = CodeStubAssembler::LoadMap(
            &raw mut (*this).base.base,
            CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base.base_CodeAssembler,
                TypedCodeAssemblerVariable_Object::value(&raw const target),
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsDictionaryMap(&raw mut (*this).base.base, map)),
            &raw mut slow_wrap,
            goto_hint::kNone,
        );
        // Check whether the length and name properties are still present as
        // AccessorInfo objects. If so, their value can be recomputed even if
        // the actual value on the object changes.
        let bit_field3 = CodeStubAssembler::LoadMapBitField3(&raw mut (*this).base.base, map);
        let number_of_own_descriptors = CodeAssembler::Signed(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_WordT::new_UintPtrT(CodeStubAssembler::DecodeWordFromWord32_BitField_i32_10_10(
                &raw mut (*this).base.base,
                TNode_Word32T::new_Uint32T(bit_field3),
            )),
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::IntPtrLessThan(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_WordT::new_IntPtrT(number_of_own_descriptors),
                TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    JSFunction::kMinDescriptorsForFastBindAndWrap as isize,
                )),
            )),
            &raw mut slow_wrap,
            goto_hint::kNone,
        );
        let descriptors = CodeAssembler_CheckedNode_b693::to_TNode_DescriptorArray_DescriptorArray(
            &mut CodeAssembler::Cast_Union_DescriptorArray_WasmStruct(
                &raw mut (*this).base.base.base_CodeAssembler,
                TorqueGeneratedExportedMacrosAssembler::LoadMapInstanceDescriptors(
                    &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
                    map,
                ),
                rt::EMPTY.as_ptr(),
            ),
        );
        ShadowRealmBuiltinsAssembler::CheckAccessor(
            this as *mut ShadowRealmBuiltinsAssembler,
            descriptors,
            CodeAssembler::IntPtrConstant(
                &raw mut (*this).base.base.base_CodeAssembler,
                JSFunctionOrBoundFunctionOrWrappedFunction::kLengthDescriptorIndex as isize,
            ),
            TNode_Name::new_ReadOnly_InternalizedString(CodeStubAssembler::LengthStringConstant(
                &raw mut (*this).base.base,
            )),
            &raw mut slow_wrap,
        );
        ShadowRealmBuiltinsAssembler::CheckAccessor(
            this as *mut ShadowRealmBuiltinsAssembler,
            descriptors,
            CodeAssembler::IntPtrConstant(
                &raw mut (*this).base.base.base_CodeAssembler,
                JSFunctionOrBoundFunctionOrWrappedFunction::kNameDescriptorIndex as isize,
            ),
            TNode_Name::new_ReadOnly_InternalizedString(CodeStubAssembler::NameStringConstant(
                &raw mut (*this).base.base,
            )),
            &raw mut slow_wrap,
        );
        // Verify that prototype matches the function prototype of the target
        // context.
        let prototype =
            TNode_Object::new_JSPrototype(CodeStubAssembler::LoadMapPrototype(&raw mut (*this).base.base, map));
        let function_map = TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
            &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
            target_context,
            Context::WRAPPED_FUNCTION_MAP_INDEX as i32,
        );
        let function_prototype = TNode_Object::new_JSPrototype(CodeStubAssembler::LoadMapPrototype(
            &raw mut (*this).base.base,
            CodeAssembler_CheckedNode_Object_1::to_TNode_Map_Map(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base.base_CodeAssembler,
                function_map,
                rt::EMPTY.as_ptr(),
            )),
        ));
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedNotEqual(
                &raw mut (*this).base.base,
                TNode_0ae0::new_Object(prototype),
                TNode_0ae0::new_Object(function_prototype),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_20900.p() }),
            )),
            &raw mut slow_wrap,
            goto_hint::kNone,
        );
        // 1. Let internalSlotsList be the internal slots listed in Table 2, plus
        // [[Prototype]] and [[Extensible]].
        // 2. Let wrapped be ! MakeBasicObject(internalSlotsList).
        // 3. Set wrapped.[[Prototype]] to
        // callerRealm.[[Intrinsics]].[[%Function.prototype%]].
        // 4. Set wrapped.[[Call]] as described in 2.1.
        // 5. Set wrapped.[[WrappedTargetFunction]] to Target.
        // 6. Set wrapped.[[Realm]] to callerRealm.
        // 7. Let result be CopyNameAndLength(wrapped, Target, "wrapped").
        // 8. If result is an Abrupt Completion, throw a TypeError exception.
        // Installed with default accessors.
        let wrapped = ShadowRealmBuiltinsAssembler::AllocateJSWrappedFunction(
            this as *mut ShadowRealmBuiltinsAssembler,
            creation_context,
            TypedCodeAssemblerVariable_Object::value(&raw const target),
        );
        // 9. Return wrapped.
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_Object::new_JSObject(wrapped),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut slow_wrap);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssembler::CallRuntime_Object_9786(
                &raw mut (*this).base.base.base_CodeAssembler,
                Runtime::kShadowRealmWrappedFunctionCreate,
                TNode_Object::new_Context(context),
                creation_context,
                TypedCodeAssemblerVariable_Object::value(&raw const target),
            ),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut bailout);
        CodeStubAssembler::ThrowTypeError_optional_TNode_Object(
            &raw mut (*this).base.base,
            context,
            message_template::kNotCallable,
            optional_TNode_Object::__Cr_new_TNode_Object_ref_0_TNode_Object_ref_389_12cda(value),
            optional_TNode_Object::new_nullopt_t(nullopt),
            optional_TNode_Object::new_nullopt_t(nullopt),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: ShadowRealmGetWrappedValueDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: ShadowRealmGetWrappedValueDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        ShadowRealmBuiltinsAssembler::ctor(this as *mut ShadowRealmBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ShadowRealmBuiltinsAssembler::dtor(this as *mut ShadowRealmBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn CallWrappedFunction(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(CallWrappedFunctionAssembler);
        CallWrappedFunctionAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"CallWrappedFunction".as_ptr(),
            c"../../src/builtins/builtins-shadow-realm-gen.cc".as_ptr(),
            220,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::CallWrappedFunction);
        CallWrappedFunctionAssembler::GenerateCallWrappedFunctionImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallWrappedFunctionAssembler {
    pub base: ShadowRealmBuiltinsAssembler,
}

impl rt::Destroy for CallWrappedFunctionAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallWrappedFunctionAssembler) { CallWrappedFunctionAssembler::dtor(this) }
}

impl CallWrappedFunctionAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        ShadowRealmBuiltinsAssembler::ctor(this as *mut ShadowRealmBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateCallWrappedFunctionImpl(this: *mut Self) {
        let argc = Self::UncheckedParameter_Int32T(this, CallTrampolineDescriptor::kActualArgumentsCount);
        let argc_ptr = CodeAssembler::ChangeInt32ToIntPtr(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_Word32T::new_Int32T(argc),
        );
        let wrapped_function = Self::Parameter_JSWrappedFunction(
            this,
            CallTrampolineDescriptor::kFunction,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_566f9.p() }),
        );
        let context = Self::Parameter_Context(
            this,
            CallTrampolineDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f9b17.p() }),
        );
        CodeStubAssembler::PerformStackCheck(&raw mut (*this).base.base, context);
        let mut call_exception = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut call_exception,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _call_exception = rt::guard(&raw mut call_exception);
        let mut target_not_callable = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut target_not_callable,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _target_not_callable = rt::guard(&raw mut target_not_callable);
        // 1. Let target be F.[[WrappedTargetFunction]].
        let target =
            CodeAssembler_CheckedNode_Object_1::to_TNode_JSReceiver_JSReceiver(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeStubAssembler::LoadObjectField(
                    &raw mut (*this).base.base,
                    TNode_HeapObject::new_JSWrappedFunction(wrapped_function),
                    offset_of!(JSWrappedFunction, wrapped_target_function_) as i32,
                ),
                rt::EMPTY.as_ptr(),
            ));
        // 4. Let callerRealm be ? GetFunctionRealm(F).
        let mut caller_context = CodeStubAssembler::LoadObjectField_Context(
            &raw mut (*this).base.base,
            TNode_HeapObject::new_JSWrappedFunction(wrapped_function),
            offset_of!(JSWrappedFunction, context_) as i32,
        );
        // 3. Let targetRealm be ? GetFunctionRealm(target).
        let mut target_context = TNode_Context::new_NativeContext(CodeStubAssembler::GetFunctionRealm(
            &raw mut (*this).base.base,
            caller_context,
            target,
            &raw mut target_not_callable,
        ));
        let mut args = rt::room!(CodeStubArguments);
        CodeStubArguments::ctor_CodeStubAssembler_ptr_TNode_IntPtrT(
            &raw mut args,
            &raw mut (*this).base.base,
            argc_ptr,
        );
        let receiver = TNode_Object::new_JSAny(CodeStubArguments::GetReceiver(&raw const args));
        // 6. Let wrappedArgs be a new empty List.
        let mut wrapped_args = CodeAssembler_CheckedNode_FixedArrayBase_1::to_TNode_FixedArray_FixedArray(
            &mut CodeAssembler::Cast_FixedArrayBase(
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeStubAssembler::AllocateFixedArray_IntPtrT(
                    &raw mut (*this).base.base,
                    PACKED_ELEMENTS,
                    argc_ptr,
                    Flags_AllocationFlag_u8::new_AllocationFlag(code_stub_assembler_allocation_flag::kNone),
                    optional_TNode_Map::new(nullopt),
                ),
                rt::EMPTY.as_ptr(),
            ),
        );
        // Fill the fixed array so that heap verifier doesn't complain about it.
        CodeStubAssembler::FillFixedArrayWithValue_IntPtrT(
            &raw mut (*this).base.base,
            PACKED_ELEMENTS,
            wrapped_args,
            CodeAssembler::IntPtrConstant(&raw mut (*this).base.base.base_CodeAssembler, 0),
            argc_ptr,
            root_index::kUndefinedValue,
        );
        // 8. Let wrappedThisArgument to ? GetWrappedValue(targetRealm, thisArgument).
        // Create wrapped value in the target realm.
        let wrapped_receiver = CodeAssembler::CallBuiltin_Object_253f(
            &raw mut (*this).base.base.base_CodeAssembler,
            builtin::ShadowRealmGetWrappedValue,
            TNode_Object::new_Context(caller_context),
            target_context,
            caller_context,
            receiver,
        );
        CodeStubAssembler::StoreFixedArrayElement_TNode_Object(
            &raw mut (*this).base.base,
            wrapped_args,
            0,
            wrapped_receiver,
            UPDATE_WRITE_BARRIER,
            check_bounds::kAlways,
        );
        // 7. For each element arg of argumentsList, do
        {
            rt::large_temp!(t_1, __Cr_function_fn_dc6de);
            CodeStubAssembler::BuildFastLoop_IntPtrT(
                &raw mut (*this).base.base,
                CodeAssembler::IntPtrConstant(&raw mut (*this).base.base.base_CodeAssembler, 0),
                CodeStubArguments::GetLengthWithoutReceiver(&raw const args),
                {
                    __Cr_function_fn_dc6de::__Cr_ctor_Lambda_void_Lambda_647_d130c(
                        t_1.p(),
                        CallWrappedFunctionAssembler_GenerateCallWrappedFunctionImpl_Lambda {
                            this_: this,
                            caller_context: &raw mut caller_context,
                            target_context: &raw mut target_context,
                            args: &raw mut args,
                            wrapped_args: &raw mut wrapped_args,
                        },
                    );
                    t_1.live()
                },
                1,
                CodeStubAssembler::kNoLoopUnrolling,
                code_stub_assembler_index_advance_mode::kPost,
            );
        }
        let mut var_exception = rt::room!(TypedCodeAssemblerVariable_Object);
        TypedCodeAssemblerVariable_Object::ctor(&raw mut var_exception, &raw mut (*this).base.base.base_CodeAssembler);
        let _var_exception = rt::guard(&raw mut var_exception);
        let mut result = TNode_Object::new();
        {
            let mut handler = rt::room!(ScopedExceptionHandler);
            ScopedExceptionHandler::ctor_CodeAssemblerLabel_ptr(
                &raw mut handler,
                &raw mut (*this).base.base.base_CodeAssembler,
                &raw mut call_exception,
                &raw mut var_exception,
            );
            let _handler = rt::guard(&raw mut handler);
            let args_count = CodeAssembler::Int32Constant(&raw mut (*this).base.base.base_CodeAssembler, 0);
            // 9. Let result be the Completion Record of Call(target,
            // wrappedThisArgument, wrappedArgs).
            result = CodeAssembler::CallBuiltin_Object_f126(
                &raw mut (*this).base.base.base_CodeAssembler,
                builtin::CallVarargs,
                TNode_Object::new_Context(target_context),
                target,
                args_count,
                argc,
                wrapped_args,
            );
        }
        // 10. If result.[[Type]] is normal or result.[[Type]] is return, then
        // 10a. Return ? GetWrappedValue(callerRealm, result.[[Value]]).
        let wrapped_result = CodeAssembler::CallBuiltin_JSAny_938d(
            &raw mut (*this).base.base.base_CodeAssembler,
            builtin::ShadowRealmGetWrappedValue,
            TNode_Object::new_Context(caller_context),
            caller_context,
            target_context,
            result,
        );
        CodeStubArguments::PopAndReturn(&raw mut args, wrapped_result);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut call_exception);
        // 11a. Throw a TypeError exception.
        ShadowRealmBuiltinsAssembler::ShadowRealmThrow(
            this as *mut ShadowRealmBuiltinsAssembler,
            context,
            message_template::kCallWrappedFunctionThrew,
            TypedCodeAssemblerVariable_Object::value(&raw const var_exception),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut target_not_callable);
        // A wrapped value should not be non-callable.
        CodeAssembler::Unreachable(&raw mut (*this).base.base.base_CodeAssembler);
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: CallTrampolineDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSWrappedFunction(
        this: *mut Self,
        index: CallTrampolineDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_JSWrappedFunction {
        CodeAssembler::Parameter_JSWrappedFunction(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Int32T(
        this: *mut Self,
        index: CallTrampolineDescriptor_ParameterIndices,
    ) -> TNode_Int32T {
        CodeAssembler::UncheckedParameter_Int32T(&raw mut (*this).base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ShadowRealmBuiltinsAssembler::dtor(this as *mut ShadowRealmBuiltinsAssembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallWrappedFunctionAssembler_GenerateCallWrappedFunctionImpl_Lambda {
    pub this_: *mut CallWrappedFunctionAssembler,
    pub caller_context: *mut TNode_Context,
    pub target_context: *mut TNode_Context,
    pub args: *mut CodeStubArguments,
    pub wrapped_args: *mut TNode_FixedArray,
}

impl CallWrappedFunctionAssembler_GenerateCallWrappedFunctionImpl_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, index: TNode_IntPtrT) {
        // 7a. Let wrappedValue be ? GetWrappedValue(targetRealm, arg).
        // Create wrapped value in the target realm.
        let wrapped_value = CodeAssembler::CallBuiltin_Object_1641(
            &raw mut (*(*this).this_).base.base.base_CodeAssembler,
            builtin::ShadowRealmGetWrappedValue,
            TNode_Object::new_Context(*(*this).caller_context),
            *(*this).target_context,
            *(*this).caller_context,
            CodeStubArguments::AtIndex_TNode_IntPtrT((*this).args, index),
        );
        // 7b. Append wrappedValue to wrappedArgs.
        CodeStubAssembler::StoreFixedArrayElement_IntPtrT_TNode_Object(
            &raw mut (*(*this).this_).base.base,
            *(*this).wrapped_args,
            CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                &raw mut (*(*this).this_).base.base.base_CodeAssembler,
                index,
                CodeAssembler::IntPtrConstant(&raw mut (*(*this).this_).base.base.base_CodeAssembler, 1),
            ),
            wrapped_value,
            UPDATE_WRITE_BARRIER,
            0,
            check_bounds::kAlways,
        );
    }
}

impl Generate {
    pub unsafe fn ShadowRealmPrototypeImportValue(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(ShadowRealmPrototypeImportValueAssembler);
        ShadowRealmPrototypeImportValueAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ShadowRealmPrototypeImportValue".as_ptr(),
            c"../../src/builtins/builtins-shadow-realm-gen.cc".as_ptr(),
            310,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::ShadowRealmPrototypeImportValue);
        ShadowRealmPrototypeImportValueAssembler::GenerateShadowRealmPrototypeImportValueImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShadowRealmPrototypeImportValueAssembler {
    pub base: ShadowRealmBuiltinsAssembler,
}

impl rt::Destroy for ShadowRealmPrototypeImportValueAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ShadowRealmPrototypeImportValueAssembler) {
        ShadowRealmPrototypeImportValueAssembler::dtor(this)
    }
}

impl ShadowRealmPrototypeImportValueAssembler {
    pub unsafe fn GenerateShadowRealmPrototypeImportValueImpl(this: *mut Self) {
        let kMethodName: *const i8 = c"ShadowRealm.prototype.importValue".as_ptr();
        let context = Self::Parameter_Context(
            this,
            Builtin_ShadowRealmPrototypeImportValue_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ce06c.p() }),
        );
        // 1. Let O be this value.
        let O = Self::Parameter_Object(
            this,
            Builtin_ShadowRealmPrototypeImportValue_InterfaceDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_56acb.p() }),
        );
        // 2. Perform ? ValidateShadowRealmObject(O).
        CodeStubAssembler::ThrowIfNotInstanceType(
            &raw mut (*this).base.base,
            context,
            O,
            JS_SHADOW_REALM_TYPE,
            kMethodName,
        );
        // 3. Let specifierString be ? ToString(specifier).
        let specifier = Self::Parameter_Object(
            this,
            Builtin_ShadowRealmPrototypeImportValue_InterfaceDescriptor::kSpecifier,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_fa73a.p() }),
        );
        let specifier_string = CodeStubAssembler::ToString_Inline(&raw mut (*this).base.base, context, specifier);
        // 4. Let exportNameString be ? ToString(exportName).
        let export_name = Self::Parameter_Object(
            this,
            Builtin_ShadowRealmPrototypeImportValue_InterfaceDescriptor::kExportName,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_cdf5e.p() }),
        );
        let export_name_string = CodeStubAssembler::ToString_Inline(&raw mut (*this).base.base, context, export_name);
        // 5. Let callerRealm be the current Realm Record.
        let caller_context = CodeStubAssembler::LoadNativeContext(&raw mut (*this).base.base, context);
        // 6. Let evalRealm be O.[[ShadowRealm]].
        // 7. Let evalContext be O.[[ExecutionContext]].
        let eval_context =
            CodeAssembler_CheckedNode_Object_1::to_TNode_NativeContext_NativeContext(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeStubAssembler::LoadObjectField(
                    &raw mut (*this).base.base,
                    CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(
                        &mut CodeAssembler::Cast_Object(
                            &raw mut (*this).base.base.base_CodeAssembler,
                            O,
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                    offset_of!(JSShadowRealm, native_context_) as i32,
                ),
                rt::EMPTY.as_ptr(),
            ));
        // 8. Return ? ShadowRealmImportValue(specifierString, exportNameString,
        // callerRealm, evalRealm, evalContext).
        let result = ShadowRealmBuiltinsAssembler::ImportValue(
            this as *mut ShadowRealmBuiltinsAssembler,
            caller_context,
            eval_context,
            specifier_string,
            export_name_string,
        );
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base.base_CodeAssembler, result);
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_ShadowRealmPrototypeImportValue_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Builtin_ShadowRealmPrototypeImportValue_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        ShadowRealmBuiltinsAssembler::ctor(this as *mut ShadowRealmBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ShadowRealmBuiltinsAssembler::dtor(this as *mut ShadowRealmBuiltinsAssembler);
    }
}

impl ShadowRealmBuiltinsAssembler {
    // https://tc39.es/proposal-shadowrealm/#sec-shadowrealmimportvalue
    pub unsafe fn ImportValue(
        this: *mut Self,
        caller_context: TNode_NativeContext,
        eval_context: TNode_NativeContext,
        specifier: TNode_String_,
        export_name: TNode_String_,
    ) -> TNode_Object {
        // 1. Assert: evalContext is an execution context associated to a ShadowRealm
        // instance's [[ExecutionContext]].
        // 2. Let innerCapability be ! NewPromiseCapability(%Promise%).
        // 3. Let runningContext be the running execution context.
        // 4. If runningContext is not already suspended, suspend runningContext.
        // 5. Push evalContext onto the execution context stack; evalContext is now
        // the running execution context.
        // 6. Perform ! HostImportModuleDynamically(null, specifierString,
        // innerCapability).
        // 7. Suspend evalContext and remove it from the execution context stack.
        // 8. Resume the context that is now on the top of the execution context stack
        // as the running execution context.
        let inner_capability = CodeAssembler::CallRuntime_Object_TNode_String_(
            &raw mut (*this).base.base_CodeAssembler,
            Runtime::kShadowRealmImportValue,
            TNode_Object::new_NativeContext(eval_context),
            specifier,
        );
        // 9. Let steps be the steps of an ExportGetter function as described below.
        // 10. Let onFulfilled be ! CreateBuiltinFunction(steps, 1, "", «
        // [[ExportNameString]] », callerRealm).
        // 11. Set onFulfilled.[[ExportNameString]] to exportNameString.
        let on_fulfilled =
            Self::AllocateImportValueFulfilledFunction(this, caller_context, eval_context, specifier, export_name);
        let on_rejected =
            CodeAssembler_CheckedNode_Object_1::to_TNode_JSFunction_JSFunction(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base_CodeAssembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                    &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                    TNode_Context::new_NativeContext(caller_context),
                    Context::SHADOW_REALM_IMPORT_VALUE_REJECTED_INDEX as i32,
                ),
                rt::EMPTY.as_ptr(),
            ));
        // 12. Let promiseCapability be ! NewPromiseCapability(%Promise%).
        let promise = TorqueGeneratedExportedMacrosAssembler::NewJSPromise(
            &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
            TNode_Context::new_NativeContext(caller_context),
        );
        // 13. Return ! PerformPromiseThen(innerCapability.[[Promise]], onFulfilled,
        // callerRealm.[[Intrinsics]].[[%ThrowTypeError%]], promiseCapability).
        CodeAssembler::CallBuiltin_Object_dcb1(
            &raw mut (*this).base.base_CodeAssembler,
            builtin::PerformPromiseThen,
            TNode_Object::new_NativeContext(caller_context),
            inner_capability,
            on_fulfilled,
            on_rejected,
            promise,
        )
    }
}

impl Generate {
    pub unsafe fn ShadowRealmImportValueFulfilled(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(ShadowRealmImportValueFulfilledAssembler);
        ShadowRealmImportValueFulfilledAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ShadowRealmImportValueFulfilled".as_ptr(),
            c"../../src/builtins/builtins-shadow-realm-gen.cc".as_ptr(),
            375,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::ShadowRealmImportValueFulfilled);
        ShadowRealmImportValueFulfilledAssembler::GenerateShadowRealmImportValueFulfilledImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShadowRealmImportValueFulfilledAssembler {
    pub base: ShadowRealmBuiltinsAssembler,
}

impl rt::Destroy for ShadowRealmImportValueFulfilledAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ShadowRealmImportValueFulfilledAssembler) {
        ShadowRealmImportValueFulfilledAssembler::dtor(this)
    }
}

impl ShadowRealmImportValueFulfilledAssembler {
    pub unsafe fn GenerateShadowRealmImportValueFulfilledImpl(this: *mut Self) {
        // An ExportGetter function is an anonymous built-in function with a
        // [[ExportNameString]] internal slot. When an ExportGetter function is called
        // with argument exports, it performs the following steps:
        // 8. Let realm be f.[[Realm]].
        let context = Self::Parameter_Context(
            this,
            Builtin_ShadowRealmImportValueFulfilled_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_8e050.p() }),
        );
        let eval_context =
            CodeAssembler_CheckedNode_Object_1::to_TNode_Context_Context(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base.base_CodeAssembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                    &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
                    context,
                    ShadowRealmBuiltinsAssembler::kEvalContextSlot as i32,
                ),
                rt::EMPTY.as_ptr(),
            ));
        let mut get_export_exception = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut get_export_exception,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _get_export_exception = rt::guard(&raw mut get_export_exception);
        // 2. Let f be the active function object.
        // 3. Let string be f.[[ExportNameString]].
        // 4. Assert: Type(string) is String.
        let export_name_string =
            CodeAssembler_CheckedNode_Object_1::to_TNode_String__String_(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base.base_CodeAssembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                    &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
                    context,
                    ShadowRealmBuiltinsAssembler::kExportNameSlot as i32,
                ),
                rt::EMPTY.as_ptr(),
            ));
        let exports_arg = Self::Parameter_JSAny(
            this,
            Builtin_ShadowRealmImportValueFulfilled_InterfaceDescriptor::kExports,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5e72c.p() }),
        );
        // 1. Assert: exports is a module namespace exotic object.
        // Spec issue: https://github.com/tc39/proposal-shadowrealm/issues/424
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(TorqueGeneratedExportedMacrosAssembler::IsJSModuleNamespace(
                &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
                TNode_Object::new_JSAny(exports_arg),
            )),
            &raw mut get_export_exception,
            goto_hint::kNone,
        );
        let exports = CodeAssembler_CheckedNode_JSAny_1::to_TNode_JSModuleNamespace_JSModuleNamespace(
            &mut CodeAssembler::Cast_JSAny(
                &raw mut (*this).base.base.base_CodeAssembler,
                exports_arg,
                rt::EMPTY.as_ptr(),
            ),
        );
        let mut var_exception = rt::room!(TypedCodeAssemblerVariable_Object);
        TypedCodeAssemblerVariable_Object::ctor(&raw mut var_exception, &raw mut (*this).base.base.base_CodeAssembler);
        let _var_exception = rt::guard(&raw mut var_exception);
        let mut value = TNode_Object::new();
        {
            let mut handler = rt::room!(ScopedExceptionHandler);
            ScopedExceptionHandler::ctor_CodeAssemblerLabel_ptr(
                &raw mut handler,
                &raw mut (*this).base.base.base_CodeAssembler,
                &raw mut get_export_exception,
                &raw mut var_exception,
            );
            let _handler = rt::guard(&raw mut handler);
            value = CodeAssembler::CallRuntime_Object_2527(
                &raw mut (*this).base.base.base_CodeAssembler,
                Runtime::kGetModuleNamespaceExport,
                TNode_Object::new_Context(eval_context),
                exports,
                export_name_string,
            );
        }
        // 9. Return ? GetWrappedValue(realm, value).
        let caller_context = CodeStubAssembler::LoadNativeContext(&raw mut (*this).base.base, context);
        let wrapped_result = CodeAssembler::CallBuiltin_Object_a126(
            &raw mut (*this).base.base.base_CodeAssembler,
            builtin::ShadowRealmGetWrappedValue,
            TNode_Object::new_NativeContext(caller_context),
            caller_context,
            eval_context,
            value,
        );
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base.base_CodeAssembler, wrapped_result);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut get_export_exception);
        let specifier_string =
            CodeAssembler_CheckedNode_Object_1::to_TNode_String__String_(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base.base_CodeAssembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                    &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
                    context,
                    ShadowRealmBuiltinsAssembler::kSpecifierSlot as i32,
                ),
                rt::EMPTY.as_ptr(),
            ));
        CodeStubAssembler::ThrowTypeError_optional_TNode_Object(
            &raw mut (*this).base.base,
            context,
            message_template::kUnresolvableExport,
            optional_TNode_Object::new_TNode_String__ref_0(specifier_string),
            optional_TNode_Object::new_TNode_String__ref_0(export_name_string),
            optional_TNode_Object::new_nullopt_t(nullopt),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_ShadowRealmImportValueFulfilled_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSAny(
        this: *mut Self,
        index: Builtin_ShadowRealmImportValueFulfilled_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_JSAny {
        CodeAssembler::Parameter_JSAny(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        ShadowRealmBuiltinsAssembler::ctor(this as *mut ShadowRealmBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ShadowRealmBuiltinsAssembler::dtor(this as *mut ShadowRealmBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn ShadowRealmImportValueRejected(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(ShadowRealmImportValueRejectedAssembler);
        ShadowRealmImportValueRejectedAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ShadowRealmImportValueRejected".as_ptr(),
            c"../../src/builtins/builtins-shadow-realm-gen.cc".as_ptr(),
            429,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::ShadowRealmImportValueRejected);
        ShadowRealmImportValueRejectedAssembler::GenerateShadowRealmImportValueRejectedImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShadowRealmImportValueRejectedAssembler {
    pub base: ShadowRealmBuiltinsAssembler,
}

impl rt::Destroy for ShadowRealmImportValueRejectedAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ShadowRealmImportValueRejectedAssembler) {
        ShadowRealmImportValueRejectedAssembler::dtor(this)
    }
}

impl ShadowRealmImportValueRejectedAssembler {
    pub unsafe fn GenerateShadowRealmImportValueRejectedImpl(this: *mut Self) {
        let context = Self::Parameter_Context(
            this,
            Builtin_ShadowRealmImportValueRejected_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_47d3b.p() }),
        );
        let exception = Self::Parameter_Object(
            this,
            Builtin_ShadowRealmImportValueRejected_InterfaceDescriptor::kException,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_37ec9.p() }),
        );
        ShadowRealmBuiltinsAssembler::ShadowRealmThrow(
            this as *mut ShadowRealmBuiltinsAssembler,
            context,
            message_template::kImportShadowRealmRejected,
            exception,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_ShadowRealmImportValueRejected_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Builtin_ShadowRealmImportValueRejected_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        ShadowRealmBuiltinsAssembler::ctor(this as *mut ShadowRealmBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ShadowRealmBuiltinsAssembler::dtor(this as *mut ShadowRealmBuiltinsAssembler);
    }
}
