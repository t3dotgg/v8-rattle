// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-shadow-realm-gen.cc

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::gen_::torque_generated::exported_macros_assembler::TorqueGeneratedExportedMacrosAssembler;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__functional::function::__Cr_function_fn_dc6de;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::source_location::source_location;
use crate::src::base::bit_field::{BitField_i32_10_10, base_kShift_f0bc7};
use crate::src::base::flags::Flags;
use crate::src::builtins::builtins::Generate;
use crate::src::builtins::builtins_descriptors::{
    Builtin_ShadowRealmImportValueFulfilled_InterfaceDescriptor,
    Builtin_ShadowRealmImportValueFulfilled_InterfaceDescriptor_ParameterIndices,
    Builtin_ShadowRealmImportValueRejected_InterfaceDescriptor,
    Builtin_ShadowRealmImportValueRejected_InterfaceDescriptor_ParameterIndices,
    Builtin_ShadowRealmPrototypeImportValue_InterfaceDescriptor,
    Builtin_ShadowRealmPrototypeImportValue_InterfaceDescriptor_ParameterIndices,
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
use crate::src::codegen::code_stub_assembler::{
    CodeStubArguments, CodeStubAssembler, code_stub_assembler_allocation_flag, code_stub_assembler_index_advance_mode,
};
use crate::src::codegen::interface_descriptors::{
    CallTrampolineDescriptor, CallTrampolineDescriptor_ParameterIndices, ShadowRealmGetWrappedValueDescriptor,
    ShadowRealmGetWrappedValueDescriptor_ParameterIndices,
};
use crate::src::codegen::tnode::{
    BoolT, Int32T, IntPtrT, IntegralT, PhiMachineRepresentationOf_Object, TNode, Uint32T, UintPtrT, Word32T, WordT,
    internal_value_39b55, internal_value_ba666,
};
use crate::src::common::globals::{branch_hint, goto_hint, int31_t};
use crate::src::common::message_template::{MessageTemplate, message_template};
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerLabel, CodeAssemblerState, CodeAssembler_CheckedNode, CodeAssembler_CheckedNode_b693,
    ScopedExceptionHandler, TypedCodeAssemblerVariable, check_bounds,
};
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::elements_kind::PACKED_ELEMENTS;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_function::{JSFunction, JSFunctionOrBoundFunctionOrWrappedFunction, JSWrappedFunction};
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::js_shadow_realm::JSShadowRealm;
use crate::src::objects::map::Map;
use crate::src::objects::module::JSModuleNamespace;
use crate::src::objects::name::Name;
use crate::src::objects::objects::{Object, UPDATE_WRITE_BARRIER};
use crate::src::objects::oddball::Null;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, String_};
use crate::src::objects::tagged::ReadOnly;
use crate::src::objects::union::{JSAny, MaybeObject, Union_Smi_Object_aab6, internal_Union_e13b5};
use crate::src::roots::roots::root_index;
use crate::src::runtime::runtime::Runtime;
use crate::src::wasm::wasm_objects::WasmStruct;
use rt::offset_of;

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
    pub const kSpecifierSlot: ShadowRealmBuiltinsAssembler_ImportValueFulfilledFunctionContextSlot =
        Self::kEvalContextSlot + 1;
    pub const kExportNameSlot: ShadowRealmBuiltinsAssembler_ImportValueFulfilledFunctionContextSlot =
        Self::kSpecifierSlot + 1;
    pub const kContextLength: ShadowRealmBuiltinsAssembler_ImportValueFulfilledFunctionContextSlot =
        Self::kExportNameSlot + 1;

    pub unsafe fn AllocateJSWrappedFunction(
        this: *mut Self,
        context: TNode<Context>,
        target: TNode<Object>,
    ) -> TNode<JSObject> {
        let native_context = CodeStubAssembler::LoadNativeContext(this as *mut CodeStubAssembler, context);
        let map = <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Map(&mut CodeAssembler::Cast_T::<Object>(
            &raw mut (*this).base.base_CodeAssembler,
            TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                TNode::<Context>::new_T::<NativeContext>(native_context),
                Context::WRAPPED_FUNCTION_MAP_INDEX as i32,
            ),
            rt::EMPTY.as_ptr(),
        ));
        let wrapped = CodeStubAssembler::AllocateJSObjectFromMap(
            this as *mut CodeStubAssembler,
            map,
            __Cr_optional_15d95::<TNode<HeapObject>>::__Cr_new_nullopt_t_7c9c5(nullopt),
            __Cr_optional_15d95::<TNode<FixedArray>>::__Cr_new_nullopt_t_7c9c5(nullopt),
            <Flags<u8>>::base_new_T_a7beb(code_stub_assembler_allocation_flag::kNone),
            CodeStubAssembler::kNoSlackTracking,
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier::<Object, { internal_value_ba666 }>(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::new_T::<JSObject>(wrapped),
            offset_of!(JSWrappedFunction, wrapped_target_function_) as i32,
            target,
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier::<Context, { internal_value_39b55 }>(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::new_T::<JSObject>(wrapped),
            offset_of!(JSWrappedFunction, context_) as i32,
            context,
        );
        wrapped
    }

    pub unsafe fn CreateImportValueFulfilledFunctionContext(
        this: *mut Self,
        caller_context: TNode<NativeContext>,
        eval_context: TNode<NativeContext>,
        specifier: TNode<String_>,
        export_name: TNode<String_>,
    ) -> TNode<Context> {
        let context = TorqueGeneratedExportedMacrosAssembler::AllocateSyntheticFunctionContext(
            &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
            caller_context,
            int31_t::new(Self::kContextLength as i32),
        );
        CodeStubAssembler::StoreContextElementNoWriteBarrier(
            this as *mut CodeStubAssembler,
            context,
            Self::kEvalContextSlot as i32,
            TNode::<Object>::new_T::<NativeContext>(eval_context),
        );
        CodeStubAssembler::StoreContextElementNoWriteBarrier(
            this as *mut CodeStubAssembler,
            context,
            Self::kSpecifierSlot as i32,
            TNode::<Object>::new_T::<String_>(specifier),
        );
        CodeStubAssembler::StoreContextElementNoWriteBarrier(
            this as *mut CodeStubAssembler,
            context,
            Self::kExportNameSlot as i32,
            TNode::<Object>::new_T::<String_>(export_name),
        );
        context
    }

    pub unsafe fn AllocateImportValueFulfilledFunction(
        this: *mut Self,
        caller_context: TNode<NativeContext>,
        eval_context: TNode<NativeContext>,
        specifier: TNode<String_>,
        export_name: TNode<String_>,
    ) -> TNode<JSFunction> {
        let function_context =
            Self::CreateImportValueFulfilledFunctionContext(this, caller_context, eval_context, specifier, export_name);
        CodeStubAssembler::AllocateRootFunctionWithContext_RootIndex(
            this as *mut CodeStubAssembler,
            root_index::kShadowRealmImportValueFulfilledSharedFun,
            function_context,
            __Cr_optional_15d95::<TNode<NativeContext>>::__Cr_new_0c043(),
        )
    }

    pub unsafe fn CheckAccessor(
        this: *mut Self,
        array: TNode<DescriptorArray>,
        index: TNode<IntPtrT>,
        name: TNode<Name>,
        bailout: *mut CodeAssemblerLabel,
    ) {
        let key =
            CodeStubAssembler::LoadKeyByDescriptorEntry_TNode_IntPtrT(this as *mut CodeStubAssembler, array, index);
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode::<Union_Smi_Object_aab6>::new_T::<Name>(key),
                TNode::<Union_Smi_Object_aab6>::new_T::<Name>(name),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_3280d.p() }),
            )),
            bailout,
            goto_hint::kNone,
        );
        let value =
            CodeStubAssembler::LoadValueByDescriptorEntry_TNode_IntPtrT(this as *mut CodeStubAssembler, array, index);
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(TorqueGeneratedExportedMacrosAssembler::IsAccessorInfo(
                &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<Object>(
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
        context: TNode<Context>,
        fallback_message: MessageTemplate,
        exception: TNode<Object>,
    ) {
        let template_index = CodeAssembler::SmiConstant(&raw mut (*this).base.base_CodeAssembler, fallback_message);
        CodeAssembler::CallRuntime_FunctionId_TNode_Object_T_TNode_Object_1410::<Smi, Object>(
            &raw mut (*this).base.base_CodeAssembler,
            Runtime::kShadowRealmThrow,
            TNode::<Object>::new_T::<Context>(context),
            template_index,
            exception,
        );
        CodeAssembler::Unreachable(&raw mut (*this).base.base_CodeAssembler);
    }
}

impl Generate {
    /// https://tc39.es/proposal-shadowrealm/#sec-getwrappedvalue
    pub unsafe fn ShadowRealmGetWrappedValue(state: *mut CodeAssemblerState) {
        // https://tc39.es/proposal-shadowrealm/#sec-getwrappedvalue
        rt::local!(assembler, ShadowRealmGetWrappedValueAssembler);
        ShadowRealmGetWrappedValueAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ShadowRealmGetWrappedValue".as_ptr(),
            c"../../src/builtins/builtins-shadow-realm-gen.cc".as_ptr(),
            110,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base, builtin::ShadowRealmGetWrappedValue);
        ShadowRealmGetWrappedValueAssembler::GenerateShadowRealmGetWrappedValueImpl(assembler);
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
        rt::local!(if_primitive, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_primitive,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_primitive = rt::guard(if_primitive);
        rt::local!(if_callable, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_callable,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_callable = rt::guard(if_callable);
        rt::local!(unwrap, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            unwrap,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _unwrap = rt::guard(unwrap);
        rt::local!(wrap, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(wrap, &raw mut (*this).base.base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _wrap = rt::guard(wrap);
        rt::local!(slow_wrap, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            slow_wrap,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _slow_wrap = rt::guard(slow_wrap);
        rt::local!(bailout, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(bailout, &raw mut (*this).base.base.base_CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _bailout = rt::guard(bailout);
        // 2. Return value.
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                &raw mut (*this).base.base,
                TNode::<MaybeObject>::new_T::<Object>(value),
            )),
            if_primitive,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::JSAnyIsNotPrimitive(
                &raw mut (*this).base.base,
                <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<Object>(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    value,
                    rt::EMPTY.as_ptr(),
                )),
            )),
            if_primitive,
            goto_hint::kNone,
        );
        // 1. If Type(value) is Object, then
        // 1a. If IsCallable(value) is false, throw a TypeError exception.
        // 1b. Return ? WrappedFunctionCreate(callerRealm, value).
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsCallable(
                &raw mut (*this).base.base,
                <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<Object>(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    value,
                    rt::EMPTY.as_ptr(),
                )),
            )),
            if_callable,
            bailout,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, if_primitive);
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base.base_CodeAssembler, value);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, if_callable);
        rt::local!(target, TypedCodeAssemblerVariable<Object>);
        TypedCodeAssemblerVariable::<Object>::ctor::<{ PhiMachineRepresentationOf_Object }>(
            target,
            &raw mut (*this).base.base.base_CodeAssembler,
        );
        let _target = rt::guard(target);
        TypedCodeAssemblerVariable::<Object>::op_assign(target, value);
        // WrappedFunctionCreate
        // https://tc39.es/proposal-shadowrealm/#sec-wrappedfunctioncreate
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsJSWrappedFunction(
                &raw mut (*this).base.base,
                <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<Object>(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    value,
                    rt::EMPTY.as_ptr(),
                )),
            )),
            unwrap,
            wrap,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, unwrap);
        // The intermediate wrapped functions are not user-visible. And calling a
        // wrapped function won't cause a side effect in the creation realm.
        // Unwrap here to avoid nested unwrapping at the call site.
        let target_wrapped_function = <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSWrappedFunction(
            &mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base.base_CodeAssembler,
                value,
                rt::EMPTY.as_ptr(),
            ),
        );
        TypedCodeAssemblerVariable::<Object>::op_assign(
            target,
            CodeStubAssembler::LoadObjectField(
                &raw mut (*this).base.base,
                TNode::<HeapObject>::new_T::<JSWrappedFunction>(target_wrapped_function),
                offset_of!(JSWrappedFunction, wrapped_target_function_) as i32,
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, wrap);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, wrap);
        // Disallow wrapping of slow-mode functions. We need to figure out
        // whether the length and name property are in the original state.
        let map = CodeStubAssembler::LoadMap(
            &raw mut (*this).base.base,
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base.base_CodeAssembler,
                TypedCodeAssemblerVariable::<Object>::value(target),
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsDictionaryMap(&raw mut (*this).base.base, map)),
            slow_wrap,
            goto_hint::kNone,
        );
        // Check whether the length and name properties are still present as
        // AccessorInfo objects. If so, their value can be recomputed even if
        // the actual value on the object changes.
        let bit_field3 = CodeStubAssembler::LoadMapBitField3(&raw mut (*this).base.base, map);
        let number_of_own_descriptors = CodeAssembler::Signed(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<WordT>::new_T::<UintPtrT>(CodeStubAssembler::DecodeWordFromWord32::<
                { base_kShift_f0bc7 },
                { BitField_i32_10_10::base_kMask_c0ddb },
            >(
                &raw mut (*this).base.base,
                TNode::<Word32T>::new_T::<Uint32T>(bit_field3),
            )),
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::IntPtrLessThan(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<WordT>::new_T::<IntPtrT>(number_of_own_descriptors),
                TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::IntPtrConstant(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    JSFunction::kMinDescriptorsForFastBindAndWrap as isize,
                )),
            )),
            slow_wrap,
            goto_hint::kNone,
        );
        // We don't need to check the exact accessor here because the only case
        // custom accessor arise is with function templates via API, and in that
        // case the object is in dictionary mode

        let descriptors = CodeAssembler_CheckedNode_b693::to_TNode_DescriptorArray(&mut CodeAssembler::Cast_T::<
            internal_Union_e13b5<DescriptorArray, WasmStruct>,
        >(
            &raw mut (*this).base.base.base_CodeAssembler,
            TorqueGeneratedExportedMacrosAssembler::LoadMapInstanceDescriptors(
                &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
                map,
            ),
            rt::EMPTY.as_ptr(),
        ));
        ShadowRealmBuiltinsAssembler::CheckAccessor(
            this as *mut ShadowRealmBuiltinsAssembler,
            descriptors,
            CodeAssembler::IntPtrConstant(
                &raw mut (*this).base.base.base_CodeAssembler,
                JSFunctionOrBoundFunctionOrWrappedFunction::kLengthDescriptorIndex as isize,
            ),
            TNode::<Name>::new_T::<ReadOnly<InternalizedString>>(CodeStubAssembler::LengthStringConstant(
                &raw mut (*this).base.base,
            )),
            slow_wrap,
        );
        ShadowRealmBuiltinsAssembler::CheckAccessor(
            this as *mut ShadowRealmBuiltinsAssembler,
            descriptors,
            CodeAssembler::IntPtrConstant(
                &raw mut (*this).base.base.base_CodeAssembler,
                JSFunctionOrBoundFunctionOrWrappedFunction::kNameDescriptorIndex as isize,
            ),
            TNode::<Name>::new_T::<ReadOnly<InternalizedString>>(CodeStubAssembler::NameStringConstant(
                &raw mut (*this).base.base,
            )),
            slow_wrap,
        );
        // Verify that prototype matches the function prototype of the target
        // context.
        let prototype = TNode::<Object>::new_T::<internal_Union_e13b5<JSReceiver, Null>>(
            CodeStubAssembler::LoadMapPrototype(&raw mut (*this).base.base, map),
        );
        let function_map = TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
            &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
            target_context,
            Context::WRAPPED_FUNCTION_MAP_INDEX as i32,
        );
        let function_prototype =
            TNode::<Object>::new_T::<internal_Union_e13b5<JSReceiver, Null>>(CodeStubAssembler::LoadMapPrototype(
                &raw mut (*this).base.base,
                <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Map(&mut CodeAssembler::Cast_T::<Object>(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    function_map,
                    rt::EMPTY.as_ptr(),
                )),
            ));
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedNotEqual(
                &raw mut (*this).base.base,
                TNode::<Union_Smi_Object_aab6>::new_T::<Object>(prototype),
                TNode::<Union_Smi_Object_aab6>::new_T::<Object>(function_prototype),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_20900.p() }),
            )),
            slow_wrap,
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
            TypedCodeAssemblerVariable::<Object>::value(target),
        );
        // 9. Return wrapped.
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<JSObject>(wrapped),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, slow_wrap);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssembler::CallRuntime_FunctionId_TNode_Object_T_TNode_Object_1410::<Context, Object>(
                &raw mut (*this).base.base.base_CodeAssembler,
                Runtime::kShadowRealmWrappedFunctionCreate,
                TNode::<Object>::new_T::<Context>(context),
                creation_context,
                TypedCodeAssemblerVariable::<Object>::value(target),
            ),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, bailout);
        CodeStubAssembler::ThrowTypeError_optional_TNode_Object(
            &raw mut (*this).base.base,
            context,
            message_template::kNotCallable,
            __Cr_optional_15d95::<TNode<Object>>::__Cr_new_T_389_124fd(value),
            __Cr_optional_15d95::<TNode<Object>>::__Cr_new_nullopt_t_7c9c5(nullopt),
            __Cr_optional_15d95::<TNode<Object>>::__Cr_new_nullopt_t_7c9c5(nullopt),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: ShadowRealmGetWrappedValueDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        // https://tc39.es/proposal-shadowrealm/#sec-getwrappedvalue
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: ShadowRealmGetWrappedValueDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        // https://tc39.es/proposal-shadowrealm/#sec-getwrappedvalue
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        ShadowRealmBuiltinsAssembler::ctor(this as *mut ShadowRealmBuiltinsAssembler, state);
        // https://tc39.es/proposal-shadowrealm/#sec-getwrappedvalue
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ShadowRealmBuiltinsAssembler::dtor(this as *mut ShadowRealmBuiltinsAssembler);
    }
}

impl Generate {
    /// https://tc39.es/proposal-shadowrealm/#sec-wrapped-function-exotic-objects-call-thisargument-argumentslist
    pub unsafe fn CallWrappedFunction(state: *mut CodeAssemblerState) {
        // https://tc39.es/proposal-shadowrealm/#sec-wrapped-function-exotic-objects-call-thisargument-argumentslist
        rt::local!(assembler, CallWrappedFunctionAssembler);
        CallWrappedFunctionAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"CallWrappedFunction".as_ptr(),
            c"../../src/builtins/builtins-shadow-realm-gen.cc".as_ptr(),
            220,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base, builtin::CallWrappedFunction);
        CallWrappedFunctionAssembler::GenerateCallWrappedFunctionImpl(assembler);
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
        // https://tc39.es/proposal-shadowrealm/#sec-wrapped-function-exotic-objects-call-thisargument-argumentslist
    }

    pub unsafe fn GenerateCallWrappedFunctionImpl(this: *mut Self) {
        let argc = Self::UncheckedParameter_Int32T(this, CallTrampolineDescriptor::kActualArgumentsCount);
        let argc_ptr = CodeAssembler::ChangeInt32ToIntPtr(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<Word32T>::new_T::<Int32T>(argc),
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
        rt::local!(call_exception, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            call_exception,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _call_exception = rt::guard(call_exception);
        rt::local!(target_not_callable, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            target_not_callable,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _target_not_callable = rt::guard(target_not_callable);
        // 1. Let target be F.[[WrappedTargetFunction]].
        let target =
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSReceiver(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeStubAssembler::LoadObjectField(
                    &raw mut (*this).base.base,
                    TNode::<HeapObject>::new_T::<JSWrappedFunction>(wrapped_function),
                    offset_of!(JSWrappedFunction, wrapped_target_function_) as i32,
                ),
                rt::EMPTY.as_ptr(),
            ));
        // 2. Assert: IsCallable(target) is true.
        // 4. Let callerRealm be ? GetFunctionRealm(F).
        let mut caller_context = CodeStubAssembler::LoadObjectField_Context(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::new_T::<JSWrappedFunction>(wrapped_function),
            offset_of!(JSWrappedFunction, context_) as i32,
        );
        // 3. Let targetRealm be ? GetFunctionRealm(target).
        let mut target_context = TNode::<Context>::new_T::<NativeContext>(CodeStubAssembler::GetFunctionRealm(
            &raw mut (*this).base.base,
            caller_context,
            target,
            target_not_callable,
        ));
        // 5. NOTE: Any exception objects produced after this point are associated
        // with callerRealm.

        rt::local!(args, CodeStubArguments);
        CodeStubArguments::ctor_CodeStubAssembler_ptr_TNode_IntPtrT(args, &raw mut (*this).base.base, argc_ptr);
        let receiver = TNode::<Object>::new_T::<JSAny>(CodeStubArguments::GetReceiver(args));
        // 6. Let wrappedArgs be a new empty List.
        let mut wrapped_args =
            <CodeAssembler_CheckedNode<FixedArrayBase, true>>::to_TNode_FixedArray(&mut CodeAssembler::Cast_T::<
                FixedArrayBase,
            >(
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeStubAssembler::AllocateFixedArray_IntPtrT(
                    &raw mut (*this).base.base,
                    PACKED_ELEMENTS,
                    argc_ptr,
                    <Flags<u8>>::base_new_T_a7beb(code_stub_assembler_allocation_flag::kNone),
                    __Cr_optional_15d95::<TNode<Map>>::__Cr_new_nullopt_t_7c9c5(nullopt),
                ),
                rt::EMPTY.as_ptr(),
            ));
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
        let wrapped_receiver =
            CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_T_1449::<Context, Context, Object, Object>(
                &raw mut (*this).base.base.base_CodeAssembler,
                builtin::ShadowRealmGetWrappedValue,
                TNode::<Object>::new_T::<Context>(caller_context),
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
            rt::temp!(t_1, __Cr_function_fn_dc6de);
            CodeStubAssembler::BuildFastLoop_IntPtrT(
                &raw mut (*this).base.base,
                CodeAssembler::IntPtrConstant(&raw mut (*this).base.base.base_CodeAssembler, 0),
                CodeStubArguments::GetLengthWithoutReceiver(args),
                {
                    __Cr_function_fn_dc6de::__Cr_ctor_Lambda_void_Lambda_647_d130c(
                        t_1.p(),
                        CallWrappedFunctionAssembler_GenerateCallWrappedFunctionImpl_Lambda {
                            this_: this,
                            caller_context: &raw mut caller_context,
                            target_context: &raw mut target_context,
                            args,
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
        rt::local!(var_exception, TypedCodeAssemblerVariable<Object>);
        TypedCodeAssemblerVariable::<Object>::ctor::<{ PhiMachineRepresentationOf_Object }>(
            var_exception,
            &raw mut (*this).base.base.base_CodeAssembler,
        );
        let _var_exception = rt::guard(var_exception);
        let result: TNode<Object> = {
            rt::local!(handler, ScopedExceptionHandler);
            ScopedExceptionHandler::ctor_CodeAssemblerLabel_ptr(
                handler,
                &raw mut (*this).base.base.base_CodeAssembler,
                call_exception,
                var_exception,
            );
            let _handler = rt::guard(handler);
            let args_count = CodeAssembler::Int32Constant(&raw mut (*this).base.base.base_CodeAssembler, 0); // args already on the stack
            // 9. Let result be the Completion Record of Call(target,
            // wrappedThisArgument, wrappedArgs).
            CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_T_T_1449::<JSReceiver, Int32T, Int32T, FixedArray, Object>(
                &raw mut (*this).base.base.base_CodeAssembler,
                builtin::CallVarargs,
                TNode::<Object>::new_T::<Context>(target_context),
                target,
                args_count,
                argc,
                wrapped_args,
            )
        };
        // 10. If result.[[Type]] is normal or result.[[Type]] is return, then
        // 10a. Return ? GetWrappedValue(callerRealm, result.[[Value]]).
        let wrapped_result =
            CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_T_1449::<Context, Context, Object, JSAny>(
                &raw mut (*this).base.base.base_CodeAssembler,
                builtin::ShadowRealmGetWrappedValue,
                TNode::<Object>::new_T::<Context>(caller_context),
                caller_context,
                target_context,
                result,
            );
        CodeStubArguments::PopAndReturn(args, wrapped_result);
        // 11. Else,
        CodeStubAssembler::Bind(&raw mut (*this).base.base, call_exception);
        // 11a. Throw a TypeError exception.
        ShadowRealmBuiltinsAssembler::ShadowRealmThrow(
            this as *mut ShadowRealmBuiltinsAssembler,
            context,
            message_template::kCallWrappedFunctionThrew,
            TypedCodeAssemblerVariable::<Object>::value(var_exception),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, target_not_callable);
        // A wrapped value should not be non-callable.
        CodeAssembler::Unreachable(&raw mut (*this).base.base.base_CodeAssembler);
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: CallTrampolineDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        // https://tc39.es/proposal-shadowrealm/#sec-wrapped-function-exotic-objects-call-thisargument-argumentslist
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSWrappedFunction(
        this: *mut Self,
        index: CallTrampolineDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<JSWrappedFunction> {
        // https://tc39.es/proposal-shadowrealm/#sec-wrapped-function-exotic-objects-call-thisargument-argumentslist
        CodeAssembler::Parameter_JSWrappedFunction(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Int32T(
        this: *mut Self,
        index: CallTrampolineDescriptor_ParameterIndices,
    ) -> TNode<Int32T> {
        // https://tc39.es/proposal-shadowrealm/#sec-wrapped-function-exotic-objects-call-thisargument-argumentslist
        CodeAssembler::UncheckedParameter::<Int32T>(&raw mut (*this).base.base.base_CodeAssembler, index)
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
    pub caller_context: *mut TNode<Context>,
    pub target_context: *mut TNode<Context>,
    pub args: *mut CodeStubArguments,
    pub wrapped_args: *mut TNode<FixedArray>,
}

impl CallWrappedFunctionAssembler_GenerateCallWrappedFunctionImpl_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, index: TNode<IntPtrT>) {
        // 7a. Let wrappedValue be ? GetWrappedValue(targetRealm, arg).
        // Create wrapped value in the target realm.
        let wrapped_value = CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_T_1449::<Context, Context, JSAny, Object>(
            &raw mut (*(*this).this_).base.base.base_CodeAssembler,
            builtin::ShadowRealmGetWrappedValue,
            TNode::<Object>::new_T::<Context>(*(*this).caller_context),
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
    /// https://tc39.es/proposal-shadowrealm/#sec-shadowrealm.prototype.importvalue
    pub unsafe fn ShadowRealmPrototypeImportValue(state: *mut CodeAssemblerState) {
        // https://tc39.es/proposal-shadowrealm/#sec-shadowrealm.prototype.importvalue
        rt::local!(assembler, ShadowRealmPrototypeImportValueAssembler);
        ShadowRealmPrototypeImportValueAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ShadowRealmPrototypeImportValue".as_ptr(),
            c"../../src/builtins/builtins-shadow-realm-gen.cc".as_ptr(),
            310,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base, builtin::ShadowRealmPrototypeImportValue);
        ShadowRealmPrototypeImportValueAssembler::GenerateShadowRealmPrototypeImportValueImpl(assembler);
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
            instance_types::JS_SHADOW_REALM_TYPE,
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
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_NativeContext(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeStubAssembler::LoadObjectField(
                    &raw mut (*this).base.base,
                    <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(
                        &mut CodeAssembler::Cast_T::<Object>(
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
    ) -> TNode<Context> {
        // https://tc39.es/proposal-shadowrealm/#sec-shadowrealm.prototype.importvalue
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Builtin_ShadowRealmPrototypeImportValue_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        // https://tc39.es/proposal-shadowrealm/#sec-shadowrealm.prototype.importvalue
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        ShadowRealmBuiltinsAssembler::ctor(this as *mut ShadowRealmBuiltinsAssembler, state);
        // https://tc39.es/proposal-shadowrealm/#sec-shadowrealm.prototype.importvalue
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ShadowRealmBuiltinsAssembler::dtor(this as *mut ShadowRealmBuiltinsAssembler);
    }
}

impl ShadowRealmBuiltinsAssembler {
    /// https://tc39.es/proposal-shadowrealm/#sec-shadowrealmimportvalue
    pub unsafe fn ImportValue(
        this: *mut Self,
        caller_context: TNode<NativeContext>,
        eval_context: TNode<NativeContext>,
        specifier: TNode<String_>,
        export_name: TNode<String_>,
    ) -> TNode<Object> {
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
        let inner_capability = CodeAssembler::CallRuntime_FunctionId_TNode_Object_T_1410::<String_, Object>(
            &raw mut (*this).base.base_CodeAssembler,
            Runtime::kShadowRealmImportValue,
            TNode::<Object>::new_T::<NativeContext>(eval_context),
            specifier,
        );
        // 9. Let steps be the steps of an ExportGetter function as described below.
        // 10. Let onFulfilled be ! CreateBuiltinFunction(steps, 1, "", «
        // [[ExportNameString]] », callerRealm).
        // 11. Set onFulfilled.[[ExportNameString]] to exportNameString.
        let on_fulfilled =
            Self::AllocateImportValueFulfilledFunction(this, caller_context, eval_context, specifier, export_name);
        let on_rejected =
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSFunction(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base_CodeAssembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                    &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                    TNode::<Context>::new_T::<NativeContext>(caller_context),
                    Context::SHADOW_REALM_IMPORT_VALUE_REJECTED_INDEX as i32,
                ),
                rt::EMPTY.as_ptr(),
            ));
        // 12. Let promiseCapability be ! NewPromiseCapability(%Promise%).
        let promise = TorqueGeneratedExportedMacrosAssembler::NewJSPromise(
            &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
            TNode::<Context>::new_T::<NativeContext>(caller_context),
        );
        // 13. Return ! PerformPromiseThen(innerCapability.[[Promise]], onFulfilled,
        // callerRealm.[[Intrinsics]].[[%ThrowTypeError%]], promiseCapability).
        CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_T_T_1449::<Object, JSFunction, JSFunction, JSPromise, Object>(
            &raw mut (*this).base.base_CodeAssembler,
            builtin::PerformPromiseThen,
            TNode::<Object>::new_T::<NativeContext>(caller_context),
            inner_capability,
            on_fulfilled,
            on_rejected,
            promise,
        )
    }
}

impl Generate {
    /// ExportGetter of
    /// https://tc39.es/proposal-shadowrealm/#sec-shadowrealmimportvalue
    pub unsafe fn ShadowRealmImportValueFulfilled(state: *mut CodeAssemblerState) {
        // ExportGetter of
        // https://tc39.es/proposal-shadowrealm/#sec-shadowrealmimportvalue
        rt::local!(assembler, ShadowRealmImportValueFulfilledAssembler);
        ShadowRealmImportValueFulfilledAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ShadowRealmImportValueFulfilled".as_ptr(),
            c"../../src/builtins/builtins-shadow-realm-gen.cc".as_ptr(),
            375,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base, builtin::ShadowRealmImportValueFulfilled);
        ShadowRealmImportValueFulfilledAssembler::GenerateShadowRealmImportValueFulfilledImpl(assembler);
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
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Context(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base.base_CodeAssembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                    &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
                    context,
                    ShadowRealmBuiltinsAssembler::kEvalContextSlot as i32,
                ),
                rt::EMPTY.as_ptr(),
            ));
        rt::local!(get_export_exception, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            get_export_exception,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _get_export_exception = rt::guard(get_export_exception);
        // 2. Let f be the active function object.
        // 3. Let string be f.[[ExportNameString]].
        // 4. Assert: Type(string) is String.
        let export_name_string =
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_String_(&mut CodeAssembler::Cast_T::<Object>(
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
            TNode::<IntegralT>::new_T::<BoolT>(TorqueGeneratedExportedMacrosAssembler::IsJSModuleNamespace(
                &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
                TNode::<Object>::new_T::<JSAny>(exports_arg),
            )),
            get_export_exception,
            goto_hint::kNone,
        );
        let exports = <CodeAssembler_CheckedNode<JSAny, true>>::to_TNode_JSModuleNamespace_JSModuleNamespace(
            &mut CodeAssembler::Cast_T::<JSAny>(
                &raw mut (*this).base.base.base_CodeAssembler,
                exports_arg,
                rt::EMPTY.as_ptr(),
            ),
        );
        // 5. Let hasOwn be ? HasOwnProperty(exports, string).
        // 6. If hasOwn is false, throw a TypeError exception.
        // 7. Let value be ? Get(exports, string).

        // The only exceptions thrown by Runtime::kGetModuleNamespaceExport are
        // either the export is not found or the module is not initialized.
        rt::local!(var_exception, TypedCodeAssemblerVariable<Object>);
        TypedCodeAssemblerVariable::<Object>::ctor::<{ PhiMachineRepresentationOf_Object }>(
            var_exception,
            &raw mut (*this).base.base.base_CodeAssembler,
        );
        let _var_exception = rt::guard(var_exception);
        let value: TNode<Object> = {
            rt::local!(handler, ScopedExceptionHandler);
            ScopedExceptionHandler::ctor_CodeAssemblerLabel_ptr(
                handler,
                &raw mut (*this).base.base.base_CodeAssembler,
                get_export_exception,
                var_exception,
            );
            let _handler = rt::guard(handler);
            CodeAssembler::CallRuntime_FunctionId_TNode_Object_T_T_1410::<JSModuleNamespace, String_, Object>(
                &raw mut (*this).base.base.base_CodeAssembler,
                Runtime::kGetModuleNamespaceExport,
                TNode::<Object>::new_T::<Context>(eval_context),
                exports,
                export_name_string,
            )
        };
        // 9. Return ? GetWrappedValue(realm, value).
        let caller_context = CodeStubAssembler::LoadNativeContext(&raw mut (*this).base.base, context);
        let wrapped_result =
            CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_T_1449::<NativeContext, Context, Object, Object>(
                &raw mut (*this).base.base.base_CodeAssembler,
                builtin::ShadowRealmGetWrappedValue,
                TNode::<Object>::new_T::<NativeContext>(caller_context),
                caller_context,
                eval_context,
                value,
            );
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base.base_CodeAssembler, wrapped_result);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, get_export_exception);
        let specifier_string =
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_String_(&mut CodeAssembler::Cast_T::<Object>(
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
            __Cr_optional_15d95::<TNode<Object>>::__Cr_new_T_389_224b1::<String_>(specifier_string),
            __Cr_optional_15d95::<TNode<Object>>::__Cr_new_T_389_224b1::<String_>(export_name_string),
            __Cr_optional_15d95::<TNode<Object>>::__Cr_new_nullopt_t_7c9c5(nullopt),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_ShadowRealmImportValueFulfilled_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        // ExportGetter of
        // https://tc39.es/proposal-shadowrealm/#sec-shadowrealmimportvalue
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSAny(
        this: *mut Self,
        index: Builtin_ShadowRealmImportValueFulfilled_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<JSAny> {
        // ExportGetter of
        // https://tc39.es/proposal-shadowrealm/#sec-shadowrealmimportvalue
        CodeAssembler::Parameter_JSAny(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        ShadowRealmBuiltinsAssembler::ctor(this as *mut ShadowRealmBuiltinsAssembler, state);
        // ExportGetter of
        // https://tc39.es/proposal-shadowrealm/#sec-shadowrealmimportvalue
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ShadowRealmBuiltinsAssembler::dtor(this as *mut ShadowRealmBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn ShadowRealmImportValueRejected(state: *mut CodeAssemblerState) {
        rt::local!(assembler, ShadowRealmImportValueRejectedAssembler);
        ShadowRealmImportValueRejectedAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ShadowRealmImportValueRejected".as_ptr(),
            c"../../src/builtins/builtins-shadow-realm-gen.cc".as_ptr(),
            429,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base, builtin::ShadowRealmImportValueRejected);
        ShadowRealmImportValueRejectedAssembler::GenerateShadowRealmImportValueRejectedImpl(assembler);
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
    ) -> TNode<Context> {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Builtin_ShadowRealmImportValueRejected_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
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
