// Copyright 2016 the V8 project authors. All rights reserved.
// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-proxy-gen.cc, src/builtins/builtins-proxy-gen.h

use crate::builtin_definitions::builtin;
use crate::gen_::torque_generated::exported_macros_assembler::TorqueGeneratedExportedMacrosAssembler;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__functional::function::__Cr_function_7c2b3;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::source_location::source_location;
use crate::src::base::bit_field::{BitField_bool_17_1, BitField_bool_18_1, BitField_u32_6_11, base_kShift_1b599};
use crate::src::base::flags::Flags;
use crate::src::builtins::builtins::{Builtins, Generate};
use crate::src::builtins::copies::lib::source_location::{
    __Cr_source_location___impl_value_17dcc, __Cr_source_location___impl_value_190ba,
    __Cr_source_location___impl_value_22099, __Cr_source_location___impl_value_260d5,
    __Cr_source_location___impl_value_51e75, __Cr_source_location___impl_value_57bce,
    __Cr_source_location___impl_value_589c5, __Cr_source_location___impl_value_5a651,
    __Cr_source_location___impl_value_5e02c, __Cr_source_location___impl_value_5f1f1,
    __Cr_source_location___impl_value_649ca, __Cr_source_location___impl_value_65dbe,
    __Cr_source_location___impl_value_6ef79, __Cr_source_location___impl_value_767dc,
    __Cr_source_location___impl_value_78c15, __Cr_source_location___impl_value_7dab7,
    __Cr_source_location___impl_value_7e27d, __Cr_source_location___impl_value_7f5ef,
    __Cr_source_location___impl_value_80b94, __Cr_source_location___impl_value_862b1,
    __Cr_source_location___impl_value_936f0, __Cr_source_location___impl_value_a38c8,
    __Cr_source_location___impl_value_af0f4, __Cr_source_location___impl_value_c24c4,
    __Cr_source_location___impl_value_c34bb, __Cr_source_location___impl_value_c9d09,
    __Cr_source_location___impl_value_d5fe7, __Cr_source_location___impl_value_dcc37,
    __Cr_source_location___impl_value_de29a, __Cr_source_location___impl_value_e00bf,
    __Cr_source_location___impl_value_ee886, __Cr_source_location___impl_value_eee4b,
};
use crate::src::builtins::copies::src::codegen::tnode::{
    PhiMachineRepresentationOf_HeapObject, PhiMachineRepresentationOf_Map, internal_value_7e54b,
};
use crate::src::codegen::code_stub_assembler::{
    CodeStubArguments, CodeStubAssembler, code_stub_assembler_allocation_flag, code_stub_assembler_same_value_mode,
};
use crate::src::codegen::interface_descriptors::{
    CallTrampolineDescriptor, CallTrampolineDescriptor_ParameterIndices, JSTrampolineDescriptor,
    JSTrampolineDescriptor_ParameterIndices, ProxyGetPropertyFastPathDescriptor,
    ProxyGetPropertyFastPathDescriptor_ParameterIndices, ProxyGetPropertyTrapResultLazyDeoptContinuationDescriptor,
    ProxyGetPropertyTrapResultLazyDeoptContinuationDescriptor_ParameterIndices,
    ProxySetPropertyTrapResultLazyDeoptContinuationDescriptor,
    ProxySetPropertyTrapResultLazyDeoptContinuationDescriptor_ParameterIndices,
};
use crate::src::codegen::tnode::{
    BoolT, Int32T, IntPtrT, IntegralT, PhiMachineRepresentationOf, PhiMachineRepresentationOf_Object, RawPtrT, TNode,
    Uint16T, Uint32T, UintPtrT, Word32T, WordT, internal_MachineRepresentationOf_01265, internal_value_39b55,
};
use crate::src::common::globals::{branch_hint, convert_receiver_mode, goto_hint, int31_t, kTaggedSize, language_mode};
use crate::src::common::message_template::message_template;
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerLabel, CodeAssemblerState, CodeAssembler_CheckedNode, TypedCodeAssemblerVariable,
};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::Handle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::ic::accessor_assembler::AccessorAssembler;
use crate::src::ic::handler_configuration::LoadHandler;
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::data_handler::DataHandler;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::hole::TheHole;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::js_proxy::{JSProxy, JSProxy_AccessKind};
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::Null;
use crate::src::objects::property_details::PropertyDetails;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::InternalizedString;
use crate::src::objects::tagged::ReadOnly;
use crate::src::objects::union::{JSAny, MaybeObject, Union_Smi_Object_aab6, internal_Union_e13b5};
use crate::src::roots::roots::root_index;
use crate::src::runtime::runtime::Runtime;
use rt::offset_of;

impl ProxiesCodeStubAssembler {
    pub unsafe fn AllocateProxy(
        this: *mut Self,
        context: TNode<Context>,
        target: TNode<JSReceiver>,
        handler: TNode<JSReceiver>,
        flags: TNode<Int32T>,
    ) -> TNode<JSProxy> {
        rt::local!(map, TypedCodeAssemblerVariable<Map>);
        TypedCodeAssemblerVariable::<Map>::ctor::<{ PhiMachineRepresentationOf_Map }>(
            map,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _map = rt::guard(map);
        rt::local!(callable_target, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            callable_target,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _callable_target = rt::guard(callable_target);
        rt::local!(constructor_target, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            constructor_target,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _constructor_target = rt::guard(constructor_target);
        rt::local!(none_target, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            none_target,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _none_target = rt::guard(none_target);
        rt::local!(create_proxy, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            create_proxy,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _create_proxy = rt::guard(create_proxy);
        let nativeContext = CodeStubAssembler::LoadNativeContext(this as *mut CodeStubAssembler, context);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsCallable(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::new_T::<JSReceiver>(target),
            )),
            callable_target,
            none_target,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, callable_target);
        // Every object that is a constructor is implicitly callable
        // so it's okay to nest this check here
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsConstructor(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::new_T::<JSReceiver>(target),
            )),
            constructor_target,
            goto_hint::kNone,
        );
        TypedCodeAssemblerVariable::<Map>::op_assign(
            map,
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Map(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base_CodeAssembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                    &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                    TNode::<Context>::new_T::<NativeContext>(nativeContext),
                    Context::PROXY_CALLABLE_MAP_INDEX as i32,
                ),
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, create_proxy);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, constructor_target);
        TypedCodeAssemblerVariable::<Map>::op_assign(
            map,
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Map(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base_CodeAssembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                    &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                    TNode::<Context>::new_T::<NativeContext>(nativeContext),
                    Context::PROXY_CONSTRUCTOR_MAP_INDEX as i32,
                ),
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, create_proxy);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, none_target);
        TypedCodeAssemblerVariable::<Map>::op_assign(
            map,
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Map(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base_CodeAssembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                    &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                    TNode::<Context>::new_T::<NativeContext>(nativeContext),
                    Context::PROXY_MAP_INDEX as i32,
                ),
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, create_proxy);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, create_proxy);
        let proxy = CodeStubAssembler::Allocate(
            this as *mut CodeStubAssembler,
            JSProxy::kSize,
            <Flags<u8>>::base_new_T_a7beb(code_stub_assembler_allocation_flag::kNone),
        );
        CodeStubAssembler::StoreMapNoWriteBarrier_TNode_Map(
            this as *mut CodeStubAssembler,
            proxy,
            TypedCodeAssemblerVariable::<Map>::value(map),
        );
        let empty_dict = root_index::kEmptyPropertyDictionary;
        CodeStubAssembler::StoreObjectFieldRoot(
            this as *mut CodeStubAssembler,
            proxy,
            offset_of!(JSProxy, base.properties_or_hash_) as i32,
            empty_dict,
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier::<JSReceiver, { internal_value_39b55 }>(
            this as *mut CodeStubAssembler,
            proxy,
            offset_of!(JSProxy, target_) as i32,
            target,
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier::<JSReceiver, { internal_value_39b55 }>(
            this as *mut CodeStubAssembler,
            proxy,
            offset_of!(JSProxy, handler_) as i32,
            handler,
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier::<Int32T, { internal_value_7e54b }>(
            this as *mut CodeStubAssembler,
            proxy,
            offset_of!(JSProxy, flags_) as i32,
            flags,
        );
        <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_JSProxy(&mut CodeAssembler::Cast_T::<HeapObject>(
            &raw mut (*this).base.base_CodeAssembler,
            proxy,
            rt::EMPTY.as_ptr(),
        ))
    }

    pub unsafe fn CreateProxyRevokeFunctionContext(
        this: *mut Self,
        proxy: TNode<JSProxy>,
        native_context: TNode<NativeContext>,
    ) -> TNode<Context> {
        let context = TorqueGeneratedExportedMacrosAssembler::AllocateSyntheticFunctionContext(
            &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
            native_context,
            int31_t::new(Self::kProxyContextLength as i32),
        );
        CodeStubAssembler::StoreContextElementNoWriteBarrier(
            this as *mut CodeStubAssembler,
            context,
            Self::kProxySlot as i32,
            TNode::<Object>::new_T::<JSProxy>(proxy),
        );
        context
    }

    pub unsafe fn AllocateProxyRevokeFunction(
        this: *mut Self,
        context: TNode<Context>,
        proxy: TNode<JSProxy>,
    ) -> TNode<JSFunction> {
        let native_context = CodeStubAssembler::LoadNativeContext(this as *mut CodeStubAssembler, context);
        let proxy_context = Self::CreateProxyRevokeFunctionContext(this, proxy, native_context);
        CodeStubAssembler::AllocateRootFunctionWithContext_RootIndex(
            this as *mut CodeStubAssembler,
            root_index::kProxyRevokeSharedFun,
            proxy_context,
            __Cr_optional_15d95::<TNode<NativeContext>>::__Cr_new_T_389_124fd(native_context),
        )
    }
}

impl Generate {
    pub unsafe fn CallProxy(state: *mut CodeAssemblerState) {
        rt::local!(assembler, CallProxyAssembler);
        CallProxyAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"CallProxy".as_ptr(),
            c"../../src/builtins/builtins-proxy-gen.cc".as_ptr(),
            95,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base, builtin::CallProxy);
        CallProxyAssembler::GenerateCallProxyImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallProxyAssembler {
    pub base: ProxiesCodeStubAssembler,
}

impl rt::Destroy for CallProxyAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallProxyAssembler) { CallProxyAssembler::dtor(this) }
}

impl CallProxyAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        ProxiesCodeStubAssembler::ctor(this as *mut ProxiesCodeStubAssembler, state);
    }

    pub unsafe fn GenerateCallProxyImpl(this: *mut Self) {
        let argc = Self::UncheckedParameter_Int32T(this, CallTrampolineDescriptor::kActualArgumentsCount);
        let argc_ptr = CodeAssembler::ChangeInt32ToIntPtr(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<Word32T>::new_T::<Int32T>(argc),
        );
        let proxy = Self::Parameter_JSProxy(
            this,
            CallTrampolineDescriptor::kFunction,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_190ba.p() }),
        );
        let context = Self::Parameter_Context(
            this,
            CallTrampolineDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a38c8.p() }),
        );
        CodeStubAssembler::PerformStackCheck(&raw mut (*this).base.base, context);
        rt::local!(throw_proxy_handler_revoked, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            throw_proxy_handler_revoked,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _throw_proxy_handler_revoked = rt::guard(throw_proxy_handler_revoked);
        rt::local!(trap_undefined, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            trap_undefined,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _trap_undefined = rt::guard(trap_undefined);
        // 1. Let handler be the value of the [[ProxyHandler]] internal slot of O.
        let handler = <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Union_Null_JSReceiver_Union_Null_JSReceiver(
            &mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeStubAssembler::LoadObjectField(
                    &raw mut (*this).base.base,
                    TNode::<HeapObject>::new_T::<JSProxy>(proxy),
                    offset_of!(JSProxy, handler_) as i32,
                ),
                rt::EMPTY.as_ptr(),
            ),
        );
        // 2. If handler is null, throw a TypeError exception.
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsNull(
                &raw mut (*this).base.base,
                TNode::<Object>::new_T::<internal_Union_e13b5<Null, JSReceiver>>(handler),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5f1f1.p() }),
            )),
            throw_proxy_handler_revoked,
            goto_hint::kNone,
        );
        // 3. Assert: Type(handler) is Object.
        // 4. Let target be the value of the [[ProxyTarget]] internal slot of O.
        let target = CodeStubAssembler::LoadObjectField(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::new_T::<JSProxy>(proxy),
            offset_of!(JSProxy, target_) as i32,
        );
        // 5. Let trap be ? GetMethod(handler, "apply").
        // 6. If trap is undefined, then
        let trap_name =
            Handle::<Name>::new_T_172::<InternalizedString>(FactoryBase::<Factory>::internal_apply_string_395c1(
                CodeAssembler::factory(&raw const (*this).base.base.base_CodeAssembler) as *mut FactoryBase<Factory>,
            ));
        let trap = TNode::<Object>::new_T::<JSAny>(CodeStubAssembler::GetMethod(
            &raw mut (*this).base.base,
            context,
            TNode::<JSAny>::new_T::<internal_Union_e13b5<Null, JSReceiver>>(handler),
            trap_name,
            trap_undefined,
        ));
        rt::local!(args, CodeStubArguments);
        CodeStubArguments::ctor_CodeStubAssembler_ptr_TNode_IntPtrT(args, &raw mut (*this).base.base, argc_ptr);
        let receiver = CodeStubArguments::GetReceiver(args);
        // 7. Let argArray be CreateArrayFromList(argumentsList).
        let array = TorqueGeneratedExportedMacrosAssembler::EmitFastNewAllArguments(
            &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
            CodeAssembler::UncheckedCast::<Context, Context>(&raw mut (*this).base.base.base_CodeAssembler, context),
            CodeAssembler::UncheckedCast::<RawPtrT, RawPtrT>(
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssembler::LoadFramePointer(&raw mut (*this).base.base.base_CodeAssembler),
            ),
            CodeAssembler::UncheckedCast::<IntPtrT, IntPtrT>(
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeStubArguments::GetLengthWithoutReceiver(args),
            ),
        );
        // 8. Return Call(trap, handler, «target, thisArgument, argArray»).
        let result =
            TNode::<Object>::new_T::<JSAny>(CodeStubAssembler::Call_TNode_Context_TNode_Object_TNode_JSAny_TNode_Ob::<
                JSAny,
                JSArray,
            >(
                &raw mut (*this).base.base,
                context,
                trap,
                TNode::<JSAny>::new_T::<internal_Union_e13b5<Null, JSReceiver>>(handler),
                target,
                receiver,
                array,
            ));
        CodeStubArguments::PopAndReturn(
            args,
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSAny(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base.base_CodeAssembler,
                result,
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, trap_undefined);
        // 6.a. Return Call(target, thisArgument, argumentsList).
        CodeAssembler::TailCallBuiltin_Builtin_TNode_Object_T_T_1481::<Object, Int32T>(
            &raw mut (*this).base.base.base_CodeAssembler,
            Builtins::Call(convert_receiver_mode::kAny),
            TNode::<Object>::new_T::<Context>(context),
            target,
            argc,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, throw_proxy_handler_revoked);
        CodeStubAssembler::ThrowTypeError(
            &raw mut (*this).base.base,
            context,
            message_template::kProxyRevoked,
            c"apply".as_ptr(),
            std::ptr::null::<i8>(),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: CallTrampolineDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSProxy(
        this: *mut Self,
        index: CallTrampolineDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<JSProxy> {
        CodeAssembler::Parameter_JSProxy(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Int32T(
        this: *mut Self,
        index: CallTrampolineDescriptor_ParameterIndices,
    ) -> TNode<Int32T> {
        CodeAssembler::UncheckedParameter::<Int32T>(&raw mut (*this).base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ProxiesCodeStubAssembler::dtor(this as *mut ProxiesCodeStubAssembler); }
}

impl Generate {
    pub unsafe fn ConstructProxy(state: *mut CodeAssemblerState) {
        rt::local!(assembler, ConstructProxyAssembler);
        ConstructProxyAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ConstructProxy".as_ptr(),
            c"../../src/builtins/builtins-proxy-gen.cc".as_ptr(),
            149,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base, builtin::ConstructProxy);
        ConstructProxyAssembler::GenerateConstructProxyImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstructProxyAssembler {
    pub base: ProxiesCodeStubAssembler,
}

impl rt::Destroy for ConstructProxyAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ConstructProxyAssembler) { ConstructProxyAssembler::dtor(this) }
}

impl ConstructProxyAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        ProxiesCodeStubAssembler::ctor(this as *mut ProxiesCodeStubAssembler, state);
    }

    pub unsafe fn GenerateConstructProxyImpl(this: *mut Self) {
        let argc = Self::UncheckedParameter_Int32T(this, JSTrampolineDescriptor::kActualArgumentsCount);
        let argc_ptr = CodeAssembler::ChangeInt32ToIntPtr(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<Word32T>::new_T::<Int32T>(argc),
        );
        let proxy = Self::Parameter_JSProxy(
            this,
            JSTrampolineDescriptor::kTarget,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_80b94.p() }),
        );
        let new_target = Self::Parameter_Object(
            this,
            JSTrampolineDescriptor::kNewTarget,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_589c5.p() }),
        );
        let context = Self::Parameter_Context(
            this,
            JSTrampolineDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_936f0.p() }),
        );
        CodeStubAssembler::PerformStackCheck(&raw mut (*this).base.base, context);
        rt::local!(throw_proxy_handler_revoked, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            throw_proxy_handler_revoked,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _throw_proxy_handler_revoked = rt::guard(throw_proxy_handler_revoked);
        rt::local!(trap_undefined, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            trap_undefined,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _trap_undefined = rt::guard(trap_undefined);
        rt::local!(not_an_object, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            not_an_object,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _not_an_object = rt::guard(not_an_object);
        // 1. Let handler be the value of the [[ProxyHandler]] internal slot of O.
        let handler = <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Union_Null_JSReceiver_Union_Null_JSReceiver(
            &mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeStubAssembler::LoadObjectField(
                    &raw mut (*this).base.base,
                    TNode::<HeapObject>::new_T::<JSProxy>(proxy),
                    offset_of!(JSProxy, handler_) as i32,
                ),
                rt::EMPTY.as_ptr(),
            ),
        );
        // 2. If handler is null, throw a TypeError exception.
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsNull(
                &raw mut (*this).base.base,
                TNode::<Object>::new_T::<internal_Union_e13b5<Null, JSReceiver>>(handler),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_af0f4.p() }),
            )),
            throw_proxy_handler_revoked,
            goto_hint::kNone,
        );
        // 3. Assert: Type(handler) is Object.
        // 4. Let target be the value of the [[ProxyTarget]] internal slot of O.
        let target = CodeStubAssembler::LoadObjectField(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::new_T::<JSProxy>(proxy),
            offset_of!(JSProxy, target_) as i32,
        );
        // 5. Let trap be ? GetMethod(handler, "construct").
        // 6. If trap is undefined, then
        let trap_name =
            Handle::<Name>::new_T_172::<InternalizedString>(FactoryBase::<Factory>::internal_construct_string_3d7fb(
                CodeAssembler::factory(&raw const (*this).base.base.base_CodeAssembler) as *mut FactoryBase<Factory>,
            ));
        let trap = TNode::<Object>::new_T::<JSAny>(CodeStubAssembler::GetMethod(
            &raw mut (*this).base.base,
            context,
            TNode::<JSAny>::new_T::<internal_Union_e13b5<Null, JSReceiver>>(handler),
            trap_name,
            trap_undefined,
        ));
        rt::local!(args, CodeStubArguments);
        CodeStubArguments::ctor_CodeStubAssembler_ptr_TNode_IntPtrT(args, &raw mut (*this).base.base, argc_ptr);
        // 7. Let argArray be CreateArrayFromList(argumentsList).
        let array = TorqueGeneratedExportedMacrosAssembler::EmitFastNewAllArguments(
            &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
            CodeAssembler::UncheckedCast::<Context, Context>(&raw mut (*this).base.base.base_CodeAssembler, context),
            CodeAssembler::UncheckedCast::<RawPtrT, RawPtrT>(
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssembler::LoadFramePointer(&raw mut (*this).base.base.base_CodeAssembler),
            ),
            CodeAssembler::UncheckedCast::<IntPtrT, IntPtrT>(
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeStubArguments::GetLengthWithoutReceiver(args),
            ),
        );
        // 8. Let newObj be ? Call(trap, handler, « target, argArray, newTarget »).
        let new_obj = CodeStubAssembler::Call_TNode_Context_TNode_Object_TNode_JSAny_TNode_Ob::<JSArray, Object>(
            &raw mut (*this).base.base,
            context,
            trap,
            TNode::<JSAny>::new_T::<internal_Union_e13b5<Null, JSReceiver>>(handler),
            target,
            array,
            new_target,
        );
        // 9. If Type(newObj) is not Object, throw a TypeError exception.
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                &raw mut (*this).base.base,
                TNode::<MaybeObject>::new_T::<JSAny>(new_obj),
            )),
            not_an_object,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::JSAnyIsNotPrimitive(
                &raw mut (*this).base.base,
                <CodeAssembler_CheckedNode<JSAny, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<JSAny>(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    new_obj,
                    rt::EMPTY.as_ptr(),
                )),
            )),
            not_an_object,
            goto_hint::kNone,
        );
        // 10. Return newObj.
        CodeStubArguments::PopAndReturn(args, new_obj);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, not_an_object);
        CodeStubAssembler::ThrowTypeError_optional_TNode_Object(
            &raw mut (*this).base.base,
            context,
            message_template::kProxyConstructNonObject,
            __Cr_optional_15d95::<TNode<Object>>::__Cr_new_T_389_224b1::<JSAny>(new_obj),
            __Cr_optional_15d95::<TNode<Object>>::__Cr_new_nullopt_t_7c9c5(nullopt),
            __Cr_optional_15d95::<TNode<Object>>::__Cr_new_nullopt_t_7c9c5(nullopt),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, trap_undefined);
        // 6.a. Assert: target has a [[Construct]] internal method.
        // 6.b. Return ? Construct(target, argumentsList, newTarget).
        CodeAssembler::TailCallBuiltin_Builtin_TNode_Object_T_T_T_1481::<Object, Object, Int32T>(
            &raw mut (*this).base.base.base_CodeAssembler,
            builtin::Construct,
            TNode::<Object>::new_T::<Context>(context),
            target,
            new_target,
            argc,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, throw_proxy_handler_revoked);
        CodeStubAssembler::ThrowTypeError(
            &raw mut (*this).base.base,
            context,
            message_template::kProxyRevoked,
            c"construct".as_ptr(),
            std::ptr::null::<i8>(),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: JSTrampolineDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSProxy(
        this: *mut Self,
        index: JSTrampolineDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<JSProxy> {
        CodeAssembler::Parameter_JSProxy(&raw mut (*this).base.base.base_CodeAssembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: JSTrampolineDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Int32T(
        this: *mut Self,
        index: JSTrampolineDescriptor_ParameterIndices,
    ) -> TNode<Int32T> {
        CodeAssembler::UncheckedParameter::<Int32T>(&raw mut (*this).base.base.base_CodeAssembler, index as i32)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ProxiesCodeStubAssembler::dtor(this as *mut ProxiesCodeStubAssembler); }
}

impl ProxiesCodeStubAssembler {
    pub unsafe fn CheckGetSetTrapResult_AccessKind(
        this: *mut Self,
        context: TNode<Context>,
        target: TNode<JSReceiver>,
        name: TNode<Name>,
        trap_result: TNode<Object>,
        access_kind: JSProxy_AccessKind,
    ) {
        // TODO(mslekova): Think of a better name for the trap_result param.
        let map = CodeStubAssembler::LoadMap(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::new_T::<JSReceiver>(target),
        );
        rt::local!(var_value, TypedCodeAssemblerVariable<Object>);
        TypedCodeAssemblerVariable::<Object>::ctor::<{ PhiMachineRepresentationOf_Object }>(
            var_value,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_value = rt::guard(var_value);
        rt::local!(var_details, TypedCodeAssemblerVariable<Uint32T>);
        TypedCodeAssemblerVariable::<Uint32T>::ctor::<{ PhiMachineRepresentationOf }>(
            var_details,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_details = rt::guard(var_details);
        rt::local!(var_raw_value, TypedCodeAssemblerVariable<Object>);
        TypedCodeAssemblerVariable::<Object>::ctor::<{ PhiMachineRepresentationOf_Object }>(
            var_raw_value,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_raw_value = rt::guard(var_raw_value);
        rt::local!(if_found_value, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_found_value,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_found_value = rt::guard(if_found_value);
        rt::local!(check_in_runtime, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            check_in_runtime,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _check_in_runtime = rt::guard(check_in_runtime);
        rt::local!(check_passed, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            check_passed,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _check_passed = rt::guard(check_passed);
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsUniqueNameNoIndex(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::new_T::<Name>(name),
            )),
            check_in_runtime,
            goto_hint::kNone,
        );
        let instance_type = CodeStubAssembler::LoadInstanceType(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::new_T::<JSReceiver>(target),
        );
        CodeStubAssembler::TryGetOwnProperty_TypedCodeAssemblerVariable_Uint32T_ptr(
            this as *mut CodeStubAssembler,
            context,
            TNode::<JSAny>::new_T::<JSReceiver>(target),
            target,
            map,
            TNode::<Int32T>::new_T::<Uint16T>(instance_type),
            name,
            if_found_value,
            var_value,
            var_details,
            var_raw_value,
            check_passed,
            check_in_runtime,
            CodeStubAssembler::kReturnAccessorPair,
            CodeStubAssembler::kExpectingAnyReceiver,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_found_value);
        {
            rt::local!(throw_non_configurable_data, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                throw_non_configurable_data,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kDeferred,
            );
            let _throw_non_configurable_data = rt::guard(throw_non_configurable_data);
            rt::local!(throw_non_configurable_accessor, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                throw_non_configurable_accessor,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kDeferred,
            );
            let _throw_non_configurable_accessor = rt::guard(throw_non_configurable_accessor);
            rt::local!(check_accessor, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                check_accessor,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _check_accessor = rt::guard(check_accessor);
            rt::local!(check_data, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                check_data,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _check_data = rt::guard(check_data);
            // If targetDesc is not undefined and targetDesc.[[Configurable]] is
            // false, then:
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsSetWord32(
                    this as *mut CodeStubAssembler,
                    TNode::<Word32T>::new_T::<Uint32T>(TypedCodeAssemblerVariable::<Uint32T>::value(var_details)),
                    PropertyDetails::kAttributesDontDeleteMask as u32,
                )),
                check_passed,
                goto_hint::kNone,
            );
            // If IsDataDescriptor(targetDesc) is true and
            // targetDesc.[[Writable]] is false, then:
            CodeStubAssembler::BranchIfAccessorPair(
                this as *mut CodeStubAssembler,
                TypedCodeAssemblerVariable::<Object>::value(var_raw_value),
                check_accessor,
                check_data,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, check_data);
            let read_only = CodeStubAssembler::IsSetWord32(
                this as *mut CodeStubAssembler,
                TNode::<Word32T>::new_T::<Uint32T>(TypedCodeAssemblerVariable::<Uint32T>::value(var_details)),
                PropertyDetails::kAttributesReadOnlyMask as u32,
            );
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(read_only),
                check_passed,
                goto_hint::kNone,
            );
            // If SameValue(trapResult, targetDesc.[[Value]]) is false,
            // throw a TypeError exception.
            CodeStubAssembler::BranchIfSameValue(
                this as *mut CodeStubAssembler,
                trap_result,
                TypedCodeAssemblerVariable::<Object>::value(var_value),
                check_passed,
                throw_non_configurable_data,
                code_stub_assembler_same_value_mode::kFull,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, check_accessor);
            let accessor_pair =
                <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<Object>(
                    &raw mut (*this).base.base_CodeAssembler,
                    TypedCodeAssemblerVariable::<Object>::value(var_raw_value),
                    rt::EMPTY.as_ptr(),
                ));
            if access_kind == JSProxy::kGet {
                rt::local!(continue_check, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    continue_check,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kDeferred,
                );
                let _continue_check = rt::guard(continue_check);
                // 10.b. If IsAccessorDescriptor(targetDesc) is true and
                // targetDesc.[[Get]] is undefined, then:
                let getter = CodeStubAssembler::LoadAccessorPairGetter(
                    this as *mut CodeStubAssembler,
                    <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_AccessorPair(&mut CodeAssembler::Cast_T::<
                        HeapObject,
                    >(
                        &raw mut (*this).base.base_CodeAssembler,
                        accessor_pair,
                        rt::EMPTY.as_ptr(),
                    )),
                );
                // Here we check for null as well because if the getter was never
                // defined it's set as null.
                CodeAssembler::GotoIf(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsUndefined(
                        this as *mut CodeStubAssembler,
                        getter,
                        SourceLocation::Current(source_location {
                            __ptr_: __Cr_source_location___impl_value_51e75.p(),
                        }),
                    )),
                    continue_check,
                    goto_hint::kNone,
                );
                CodeAssembler::GotoIf(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsNull(
                        this as *mut CodeStubAssembler,
                        getter,
                        SourceLocation::Current(source_location {
                            __ptr_: __Cr_source_location___impl_value_d5fe7.p(),
                        }),
                    )),
                    continue_check,
                    goto_hint::kNone,
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, check_passed);
                // 10.b.i. If trapResult is not undefined, throw a TypeError exception.
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, continue_check);
                CodeAssembler::GotoIfNot(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsUndefined(
                        this as *mut CodeStubAssembler,
                        trap_result,
                        SourceLocation::Current(source_location {
                            __ptr_: __Cr_source_location___impl_value_6ef79.p(),
                        }),
                    )),
                    throw_non_configurable_accessor,
                    goto_hint::kNone,
                );
            } else {
                // 11.b.i. If targetDesc.[[Set]] is undefined, throw a TypeError
                // exception.
                let setter = CodeStubAssembler::LoadAccessorPairSetter(
                    this as *mut CodeStubAssembler,
                    <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_AccessorPair(&mut CodeAssembler::Cast_T::<
                        HeapObject,
                    >(
                        &raw mut (*this).base.base_CodeAssembler,
                        accessor_pair,
                        rt::EMPTY.as_ptr(),
                    )),
                );
                CodeAssembler::GotoIf(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsUndefined(
                        this as *mut CodeStubAssembler,
                        setter,
                        SourceLocation::Current(source_location {
                            __ptr_: __Cr_source_location___impl_value_78c15.p(),
                        }),
                    )),
                    throw_non_configurable_accessor,
                    goto_hint::kNone,
                );
                CodeAssembler::GotoIf(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsNull(
                        this as *mut CodeStubAssembler,
                        setter,
                        SourceLocation::Current(source_location {
                            __ptr_: __Cr_source_location___impl_value_65dbe.p(),
                        }),
                    )),
                    throw_non_configurable_accessor,
                    goto_hint::kNone,
                );
            }
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, check_passed);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, throw_non_configurable_data);
            if access_kind == JSProxy::kGet {
                CodeStubAssembler::ThrowTypeError_optional_TNode_Object(
                    this as *mut CodeStubAssembler,
                    context,
                    message_template::kProxyGetNonConfigurableData,
                    __Cr_optional_15d95::<TNode<Object>>::__Cr_new_T_389_224b1::<Name>(name),
                    __Cr_optional_15d95::<TNode<Object>>::__Cr_new_T_389_124fd(
                        TypedCodeAssemblerVariable::<Object>::value(var_value),
                    ),
                    __Cr_optional_15d95::<TNode<Object>>::__Cr_new_T_389_124fd(trap_result),
                );
            } else {
                CodeStubAssembler::ThrowTypeError_optional_TNode_Object(
                    this as *mut CodeStubAssembler,
                    context,
                    message_template::kProxySetFrozenData,
                    __Cr_optional_15d95::<TNode<Object>>::__Cr_new_T_389_224b1::<Name>(name),
                    __Cr_optional_15d95::<TNode<Object>>::__Cr_new_nullopt_t_7c9c5(nullopt),
                    __Cr_optional_15d95::<TNode<Object>>::__Cr_new_nullopt_t_7c9c5(nullopt),
                );
            }
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, throw_non_configurable_accessor);
            if access_kind == JSProxy::kGet {
                CodeStubAssembler::ThrowTypeError_optional_TNode_Object(
                    this as *mut CodeStubAssembler,
                    context,
                    message_template::kProxyGetNonConfigurableAccessor,
                    __Cr_optional_15d95::<TNode<Object>>::__Cr_new_T_389_224b1::<Name>(name),
                    __Cr_optional_15d95::<TNode<Object>>::__Cr_new_T_389_124fd(trap_result),
                    __Cr_optional_15d95::<TNode<Object>>::__Cr_new_nullopt_t_7c9c5(nullopt),
                );
            } else {
                CodeStubAssembler::ThrowTypeError_optional_TNode_Object(
                    this as *mut CodeStubAssembler,
                    context,
                    message_template::kProxySetFrozenAccessor,
                    __Cr_optional_15d95::<TNode<Object>>::__Cr_new_T_389_224b1::<Name>(name),
                    __Cr_optional_15d95::<TNode<Object>>::__Cr_new_nullopt_t_7c9c5(nullopt),
                    __Cr_optional_15d95::<TNode<Object>>::__Cr_new_nullopt_t_7c9c5(nullopt),
                );
            }
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, check_in_runtime);
            CodeAssembler::CallRuntime_FunctionId_TNode_Object_T_T_TNode_Object_T_1410::<Name, JSReceiver, Smi>(
                &raw mut (*this).base.base_CodeAssembler,
                Runtime::kCheckProxyGetSetTrapResult,
                TNode::<Object>::new_T::<Context>(context),
                name,
                target,
                trap_result,
                CodeAssembler::compiler_SmiConstant_T_668_08d8b(&raw mut (*this).base.base_CodeAssembler, access_kind),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, check_passed);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, check_passed);
        }
    }

    pub unsafe fn CheckHasTrapResult(
        this: *mut Self,
        context: TNode<Context>,
        target: TNode<JSReceiver>,
        name: TNode<Name>,
    ) {
        let target_map = CodeStubAssembler::LoadMap(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::new_T::<JSReceiver>(target),
        );
        rt::local!(var_value, TypedCodeAssemblerVariable<Object>);
        TypedCodeAssemblerVariable::<Object>::ctor::<{ PhiMachineRepresentationOf_Object }>(
            var_value,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_value = rt::guard(var_value);
        rt::local!(var_details, TypedCodeAssemblerVariable<Uint32T>);
        TypedCodeAssemblerVariable::<Uint32T>::ctor::<{ PhiMachineRepresentationOf }>(
            var_details,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_details = rt::guard(var_details);
        rt::local!(var_raw_value, TypedCodeAssemblerVariable<Object>);
        TypedCodeAssemblerVariable::<Object>::ctor::<{ PhiMachineRepresentationOf_Object }>(
            var_raw_value,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_raw_value = rt::guard(var_raw_value);
        rt::local!(if_found_value, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_found_value,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _if_found_value = rt::guard(if_found_value);
        rt::local!(throw_non_configurable, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            throw_non_configurable,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _throw_non_configurable = rt::guard(throw_non_configurable);
        rt::local!(throw_non_extensible, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            throw_non_extensible,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _throw_non_extensible = rt::guard(throw_non_extensible);
        rt::local!(check_passed, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            check_passed,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _check_passed = rt::guard(check_passed);
        rt::local!(check_in_runtime, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            check_in_runtime,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _check_in_runtime = rt::guard(check_in_runtime);
        // 9.a. Let targetDesc be ? target.[[GetOwnProperty]](P).
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsUniqueNameNoIndex(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::new_T::<Name>(name),
            )),
            check_in_runtime,
            goto_hint::kNone,
        );
        let instance_type = CodeStubAssembler::LoadInstanceType(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::new_T::<JSReceiver>(target),
        );
        CodeStubAssembler::TryGetOwnProperty_TypedCodeAssemblerVariable_Uint32T_ptr(
            this as *mut CodeStubAssembler,
            context,
            TNode::<JSAny>::new_T::<JSReceiver>(target),
            target,
            target_map,
            TNode::<Int32T>::new_T::<Uint16T>(instance_type),
            name,
            if_found_value,
            var_value,
            var_details,
            var_raw_value,
            check_passed,
            check_in_runtime,
            CodeStubAssembler::kReturnAccessorPair,
            CodeStubAssembler::kExpectingAnyReceiver,
        );
        // 9.b. If targetDesc is not undefined, then (see 9.b.i. below).
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_found_value);
        // 9.b.i. If targetDesc.[[Configurable]] is false, throw a TypeError
        // exception.
        let non_configurable = CodeStubAssembler::IsSetWord32(
            this as *mut CodeStubAssembler,
            TNode::<Word32T>::new_T::<Uint32T>(TypedCodeAssemblerVariable::<Uint32T>::value(var_details)),
            PropertyDetails::kAttributesDontDeleteMask as u32,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(non_configurable),
            throw_non_configurable,
            goto_hint::kNone,
        );
        // 9.b.ii. Let extensibleTarget be ? IsExtensible(target).
        let target_extensible = CodeStubAssembler::IsExtensibleMap(this as *mut CodeStubAssembler, target_map);
        // 9.b.iii. If extensibleTarget is false, throw a TypeError exception.
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(target_extensible),
            throw_non_extensible,
            goto_hint::kNone,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, check_passed);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, throw_non_configurable);
        CodeStubAssembler::ThrowTypeError_optional_TNode_Object(
            this as *mut CodeStubAssembler,
            context,
            message_template::kProxyHasNonConfigurable,
            __Cr_optional_15d95::<TNode<Object>>::__Cr_new_T_389_224b1::<Name>(name),
            __Cr_optional_15d95::<TNode<Object>>::__Cr_new_nullopt_t_7c9c5(nullopt),
            __Cr_optional_15d95::<TNode<Object>>::__Cr_new_nullopt_t_7c9c5(nullopt),
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, throw_non_extensible);
        CodeStubAssembler::ThrowTypeError_optional_TNode_Object(
            this as *mut CodeStubAssembler,
            context,
            message_template::kProxyHasNonExtensible,
            __Cr_optional_15d95::<TNode<Object>>::__Cr_new_T_389_224b1::<Name>(name),
            __Cr_optional_15d95::<TNode<Object>>::__Cr_new_nullopt_t_7c9c5(nullopt),
            __Cr_optional_15d95::<TNode<Object>>::__Cr_new_nullopt_t_7c9c5(nullopt),
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, check_in_runtime);
        CodeAssembler::CallRuntime_FunctionId_TNode_Object_T_T_1410::<Name, JSReceiver, Object>(
            &raw mut (*this).base.base_CodeAssembler,
            Runtime::kCheckProxyHasTrapResult,
            TNode::<Object>::new_T::<Context>(context),
            name,
            target,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, check_passed);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, check_passed);
    }

    pub unsafe fn CheckDeleteTrapResult(
        this: *mut Self,
        context: TNode<Context>,
        target: TNode<JSReceiver>,
        name: TNode<Name>,
    ) {
        let target_map = CodeStubAssembler::LoadMap(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::new_T::<JSReceiver>(target),
        );
        rt::local!(var_value, TypedCodeAssemblerVariable<Object>);
        TypedCodeAssemblerVariable::<Object>::ctor::<{ PhiMachineRepresentationOf_Object }>(
            var_value,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_value = rt::guard(var_value);
        rt::local!(var_details, TypedCodeAssemblerVariable<Uint32T>);
        TypedCodeAssemblerVariable::<Uint32T>::ctor::<{ PhiMachineRepresentationOf }>(
            var_details,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_details = rt::guard(var_details);
        rt::local!(var_raw_value, TypedCodeAssemblerVariable<Object>);
        TypedCodeAssemblerVariable::<Object>::ctor::<{ PhiMachineRepresentationOf_Object }>(
            var_raw_value,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_raw_value = rt::guard(var_raw_value);
        rt::local!(if_found_value, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_found_value,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _if_found_value = rt::guard(if_found_value);
        rt::local!(throw_non_configurable, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            throw_non_configurable,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _throw_non_configurable = rt::guard(throw_non_configurable);
        rt::local!(throw_non_extensible, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            throw_non_extensible,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _throw_non_extensible = rt::guard(throw_non_extensible);
        rt::local!(check_passed, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            check_passed,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _check_passed = rt::guard(check_passed);
        rt::local!(check_in_runtime, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            check_in_runtime,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _check_in_runtime = rt::guard(check_in_runtime);
        // 10. Let targetDesc be ? target.[[GetOwnProperty]](P).
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsUniqueNameNoIndex(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::new_T::<Name>(name),
            )),
            check_in_runtime,
            goto_hint::kNone,
        );
        let instance_type = CodeStubAssembler::LoadInstanceType(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::new_T::<JSReceiver>(target),
        );
        CodeStubAssembler::TryGetOwnProperty_TypedCodeAssemblerVariable_Uint32T_ptr(
            this as *mut CodeStubAssembler,
            context,
            TNode::<JSAny>::new_T::<JSReceiver>(target),
            target,
            target_map,
            TNode::<Int32T>::new_T::<Uint16T>(instance_type),
            name,
            if_found_value,
            var_value,
            var_details,
            var_raw_value,
            check_passed,
            check_in_runtime,
            CodeStubAssembler::kReturnAccessorPair,
            CodeStubAssembler::kExpectingAnyReceiver,
        );
        // 11. If targetDesc is undefined, return true.
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_found_value);
        // 12. If targetDesc.[[Configurable]] is false, throw a TypeError exception.
        let non_configurable = CodeStubAssembler::IsSetWord32(
            this as *mut CodeStubAssembler,
            TNode::<Word32T>::new_T::<Uint32T>(TypedCodeAssemblerVariable::<Uint32T>::value(var_details)),
            PropertyDetails::kAttributesDontDeleteMask as u32,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(non_configurable),
            throw_non_configurable,
            goto_hint::kNone,
        );
        // 13. Let extensibleTarget be ? IsExtensible(target).
        let target_extensible = CodeStubAssembler::IsExtensibleMap(this as *mut CodeStubAssembler, target_map);
        // 14. If extensibleTarget is false, throw a TypeError exception.
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(target_extensible),
            throw_non_extensible,
            goto_hint::kNone,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, check_passed);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, throw_non_configurable);
        CodeStubAssembler::ThrowTypeError_optional_TNode_Object(
            this as *mut CodeStubAssembler,
            context,
            message_template::kProxyDeletePropertyNonConfigurable,
            __Cr_optional_15d95::<TNode<Object>>::__Cr_new_T_389_224b1::<Name>(name),
            __Cr_optional_15d95::<TNode<Object>>::__Cr_new_nullopt_t_7c9c5(nullopt),
            __Cr_optional_15d95::<TNode<Object>>::__Cr_new_nullopt_t_7c9c5(nullopt),
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, throw_non_extensible);
        CodeStubAssembler::ThrowTypeError_optional_TNode_Object(
            this as *mut CodeStubAssembler,
            context,
            message_template::kProxyDeletePropertyNonExtensible,
            __Cr_optional_15d95::<TNode<Object>>::__Cr_new_T_389_224b1::<Name>(name),
            __Cr_optional_15d95::<TNode<Object>>::__Cr_new_nullopt_t_7c9c5(nullopt),
            __Cr_optional_15d95::<TNode<Object>>::__Cr_new_nullopt_t_7c9c5(nullopt),
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, check_in_runtime);
        CodeAssembler::CallRuntime_FunctionId_TNode_Object_T_T_1410::<Name, JSReceiver, Object>(
            &raw mut (*this).base.base_CodeAssembler,
            Runtime::kCheckProxyDeleteTrapResult,
            TNode::<Object>::new_T::<Context>(context),
            name,
            target,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, check_passed);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, check_passed);
    }
}

impl Generate {
    pub unsafe fn ProxyGetPropertyFastPath(state: *mut CodeAssemblerState) {
        rt::local!(assembler, ProxyGetPropertyFastPathAssembler);
        ProxyGetPropertyFastPathAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ProxyGetPropertyFastPath".as_ptr(),
            c"../../src/builtins/builtins-proxy-gen.cc".as_ptr(),
            433,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base, builtin::ProxyGetPropertyFastPath);
        ProxyGetPropertyFastPathAssembler::GenerateProxyGetPropertyFastPathImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProxyGetPropertyFastPathAssembler {
    pub base: ProxiesCodeStubAssembler,
}

impl rt::Destroy for ProxyGetPropertyFastPathAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ProxyGetPropertyFastPathAssembler) { ProxyGetPropertyFastPathAssembler::dtor(this) }
}

impl ProxyGetPropertyFastPathAssembler {
    pub unsafe fn GenerateProxyGetPropertyFastPathImpl(this: *mut Self) {
        let proxy = Self::Parameter_JSProxy(
            this,
            ProxyGetPropertyFastPathDescriptor::kProxy,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_7dab7.p() }),
        );
        let name = Self::Parameter_Name(
            this,
            ProxyGetPropertyFastPathDescriptor::kName,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_7f5ef.p() }),
        );
        let receiver = Self::Parameter_JSAny(
            this,
            ProxyGetPropertyFastPathDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5e02c.p() }),
        );
        let handler = Self::Parameter_DataHandler(
            this,
            ProxyGetPropertyFastPathDescriptor::kHandler,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_22099.p() }),
        );
        let context = Self::Parameter_Context(
            this,
            ProxyGetPropertyFastPathDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_de29a.p() }),
        );
        rt::local!(accessors, AccessorAssembler);
        AccessorAssembler::ctor(accessors, CodeAssembler::state(&raw mut (*this).base.base.base_CodeAssembler));
        let _accessors = rt::guard(accessors);
        rt::local!(miss, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(miss, &raw mut (*this).base.base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _miss = rt::guard(miss);
        // Map checks on target. If the target changes shape the property might have
        // become non-configurable which needs more checking.
        // TODO(olivf): Support a relaxed mode where we can do the required checks
        // from LoadIC::ComputeHandler dynamically here instead.
        let target =
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeStubAssembler::LoadObjectField(
                    &raw mut (*this).base.base,
                    TNode::<HeapObject>::new_T::<JSProxy>(proxy),
                    offset_of!(JSProxy, target_) as i32,
                ),
                rt::EMPTY.as_ptr(),
            ));
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                &raw mut (*this).base.base,
                TNode::<Union_Smi_Object_aab6>::new_T::<HeapObject>(target),
                TNode::<Union_Smi_Object_aab6>::new_T::<ReadOnly<Null>>(CodeStubAssembler::NullConstant(
                    &raw mut (*this).base.base,
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_767dc.p() }),
            )),
            miss,
            goto_hint::kNone,
        );
        let maybe_target_check_map =
            AccessorAssembler::LoadHandlerDataField(accessors, handler, LoadHandler::kProxyTargetMapDataIndex);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsCleared(
                &raw mut (*this).base.base,
                maybe_target_check_map,
            )),
            miss,
            goto_hint::kNone,
        );
        let target_check_map =
            <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_Map(&mut CodeAssembler::Cast_T::<HeapObject>(
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeStubAssembler::GetHeapObjectAssumeWeak(&raw mut (*this).base.base, maybe_target_check_map),
                rt::EMPTY.as_ptr(),
            ));
        let target_map = CodeStubAssembler::LoadMap(&raw mut (*this).base.base, target);
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                &raw mut (*this).base.base,
                TNode::<Union_Smi_Object_aab6>::new_T::<Map>(target_check_map),
                TNode::<Union_Smi_Object_aab6>::new_T::<Map>(target_map),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c9d09.p() }),
            )),
            miss,
            goto_hint::kNone,
        );
        // LoadIC
        let mut proxy_handler_obj =
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeStubAssembler::LoadObjectField(
                    &raw mut (*this).base.base,
                    TNode::<HeapObject>::new_T::<JSProxy>(proxy),
                    offset_of!(JSProxy, handler_) as i32,
                ),
                rt::EMPTY.as_ptr(),
            ));
        let maybe_load_ic_map = CodeStubAssembler::LoadMaybeWeakObjectField(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::new_T::<DataHandler>(handler),
            DataHandler::OffsetOf(LoadHandler::kProxyHandlerMapDataIndex - 1),
        );
        let load_ic_handler = TNode::<Word32T>::new_T::<Int32T>(CodeStubAssembler::SmiToInt32(
            &raw mut (*this).base.base,
            <CodeAssembler_CheckedNode<MaybeObject, true>>::to_TNode_Smi(&mut CodeAssembler::Cast_T::<MaybeObject>(
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeStubAssembler::LoadMaybeWeakObjectField(
                    &raw mut (*this).base.base,
                    TNode::<HeapObject>::new_T::<DataHandler>(handler),
                    DataHandler::OffsetOf(LoadHandler::kProxyGetSmiHandlerDataIndex - 1),
                ),
                rt::EMPTY.as_ptr(),
            )),
        ));
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsCleared(
                &raw mut (*this).base.base,
                maybe_load_ic_map,
            )),
            miss,
            goto_hint::kNone,
        );
        let load_ic_map =
            <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_Map(&mut CodeAssembler::Cast_T::<HeapObject>(
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeStubAssembler::GetHeapObjectAssumeWeak(&raw mut (*this).base.base, maybe_load_ic_map),
                rt::EMPTY.as_ptr(),
            ));
        let handler_map = CodeStubAssembler::LoadMap(&raw mut (*this).base.base, proxy_handler_obj);
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                &raw mut (*this).base.base,
                TNode::<Union_Smi_Object_aab6>::new_T::<Map>(load_ic_map),
                TNode::<Union_Smi_Object_aab6>::new_T::<Map>(handler_map),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5a651.p() }),
            )),
            miss,
            goto_hint::kNone,
        );
        // Inline HandleLoadField
        let offset_in_words = CodeAssembler::Signed(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<WordT>::new_T::<UintPtrT>(CodeStubAssembler::DecodeWordFromWord32::<
                { base_kShift_1b599 },
                { BitField_u32_6_11::base_kMask_e7015 },
            >(&raw mut (*this).base.base, load_ic_handler)),
        );
        let offset = CodeAssembler::IntPtrMul_TNode_IntPtrT(
            &raw mut (*this).base.base.base_CodeAssembler,
            offset_in_words,
            CodeAssembler::IntPtrConstant(&raw mut (*this).base.base.base_CodeAssembler, kTaggedSize as isize),
        );
        let is_inobject = CodeStubAssembler::internal_IsSetWord32_TNode_Word32T_3401_342b1::<
            { BitField_bool_17_1::base_kMask_11d7b },
        >(&raw mut (*this).base.base, load_ic_handler);
        let property_storage: TNode<HeapObject> = {
            rt::temp!(t_1, __Cr_function_7c2b3<TNode<HeapObject>>);
            rt::temp!(t_2, __Cr_function_7c2b3<TNode<HeapObject>>);
            __Cr_function_7c2b3::<TNode<HeapObject>>::__Cr_ctor_Lambda_void_Lambda_647_00b2f(
                t_1.p(),
                ProxyGetPropertyFastPathAssembler_GenerateProxyGetPropertyFastPathImpl_Lambda_490 {
                    proxy_handler_obj: &raw mut proxy_handler_obj,
                },
            );
            CodeStubAssembler::Select::<HeapObject, { PhiMachineRepresentationOf_HeapObject }>(
                &raw mut (*this).base.base,
                is_inobject,
                t_1.live(),
                {
                    __Cr_function_7c2b3::<TNode<HeapObject>>::__Cr_ctor_Lambda_void_Lambda_647_1009d(
                        t_2.p(),
                        ProxyGetPropertyFastPathAssembler_GenerateProxyGetPropertyFastPathImpl_Lambda_491 {
                            this_: this,
                            proxy_handler_obj: &raw mut proxy_handler_obj,
                        },
                    );
                    t_2.live()
                },
                branch_hint::kNone,
            )
        };
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::internal_IsSetWord32_TNode_Word32T_3401_342b1::<
                { BitField_bool_18_1::base_kMask_2aca7 },
            >(&raw mut (*this).base.base, load_ic_handler)),
            miss,
            goto_hint::kNone,
        );
        let trap =
            CodeStubAssembler::LoadObjectField_TNode_IntPtrT(&raw mut (*this).base.base, property_storage, offset);
        // CallIC
        {
            let maybe_call_ic_target = CodeStubAssembler::LoadMaybeWeakObjectField(
                &raw mut (*this).base.base,
                TNode::<HeapObject>::new_T::<DataHandler>(handler),
                DataHandler::OffsetOf(LoadHandler::kProxyTrapMethodDataIndex - 1),
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsCleared(
                    &raw mut (*this).base.base,
                    maybe_call_ic_target,
                )),
                miss,
                goto_hint::kNone,
            );
            let call_ic_target = TNode::<Object>::new_T::<HeapObject>(CodeStubAssembler::GetHeapObjectAssumeWeak(
                &raw mut (*this).base.base,
                maybe_call_ic_target,
            ));
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                    &raw mut (*this).base.base,
                    TNode::<Union_Smi_Object_aab6>::new_T::<Object>(call_ic_target),
                    TNode::<Union_Smi_Object_aab6>::new_T::<Object>(trap),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_dcc37.p() }),
                )),
                miss,
                goto_hint::kNone,
            );
            let counter = <CodeAssembler_CheckedNode<MaybeObject, true>>::to_TNode_Smi(&mut CodeAssembler::Cast_T::<
                MaybeObject,
            >(
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeStubAssembler::LoadMaybeWeakObjectField(
                    &raw mut (*this).base.base,
                    TNode::<HeapObject>::new_T::<DataHandler>(handler),
                    DataHandler::OffsetOf(LoadHandler::kProxyCounterDataIndex - 1),
                ),
                rt::EMPTY.as_ptr(),
            ));
            rt::local!(done_increment, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                done_increment,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _done_increment = rt::guard(done_increment);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::SmiEqual(
                    &raw mut (*this).base.base,
                    counter,
                    CodeAssembler::SmiConstant(&raw mut (*this).base.base.base_CodeAssembler, Smi::kMaxValue),
                )),
                done_increment,
                goto_hint::kNone,
            );
            let new_counter = CodeStubAssembler::SmiAdd(
                &raw mut (*this).base.base,
                counter,
                CodeAssembler::SmiConstant(&raw mut (*this).base.base.base_CodeAssembler, 1),
            );
            // DataHandler fields are 1-indexed for DataHandler::OffsetOf, so
            // subtract 1.
            CodeStubAssembler::StoreObjectFieldNoWriteBarrier::<
                Smi,
                { internal_MachineRepresentationOf_01265::<Smi>::value },
            >(
                &raw mut (*this).base.base,
                TNode::<HeapObject>::new_T::<DataHandler>(handler),
                DataHandler::OffsetOf(LoadHandler::kProxyCounterDataIndex - 1),
                new_counter,
            );
            CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, done_increment);
            CodeStubAssembler::Bind(&raw mut (*this).base.base, done_increment);
            let trap_function =
                <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSFunction(&mut CodeAssembler::Cast_T::<Object>(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    trap,
                    rt::EMPTY.as_ptr(),
                ));
            let proxy_receiver = <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_JSAny(
                &mut CodeAssembler::Cast_T::<HeapObject>(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    proxy_handler_obj,
                    rt::EMPTY.as_ptr(),
                ),
            );
            let target_any = <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_JSAny(
                &mut CodeAssembler::Cast_T::<HeapObject>(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    target,
                    rt::EMPTY.as_ptr(),
                ),
            );
            let result = TNode::<Object>::new_T::<JSAny>(CodeStubAssembler::CallFunction_TNode_JSAny_7baa(
                &raw mut (*this).base.base,
                context,
                trap_function,
                convert_receiver_mode::kNotNullOrUndefined,
                proxy_receiver,
                target_any,
                name,
                receiver,
            ));
            rt::local!(check_result, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                check_result,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kDeferred,
            );
            let _check_result = rt::guard(check_result);
            let new_target_map = CodeStubAssembler::LoadMap(&raw mut (*this).base.base, target);
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                    &raw mut (*this).base.base,
                    TNode::<Union_Smi_Object_aab6>::new_T::<Map>(target_check_map),
                    TNode::<Union_Smi_Object_aab6>::new_T::<Map>(new_target_map),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_57bce.p() }),
                )),
                check_result,
                goto_hint::kNone,
            );
            CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base.base_CodeAssembler, result);
            CodeStubAssembler::Bind(&raw mut (*this).base.base, check_result);
            ProxiesCodeStubAssembler::CheckGetSetTrapResult_AccessKind(
                this as *mut ProxiesCodeStubAssembler,
                context,
                <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_JSReceiver(&mut CodeAssembler::Cast_T::<
                    HeapObject,
                >(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    target,
                    rt::EMPTY.as_ptr(),
                )),
                name,
                result,
                JSProxy::kGet,
            );
            CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base.base_CodeAssembler, result);
        }
        CodeStubAssembler::Bind(&raw mut (*this).base.base, miss);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<ReadOnly<TheHole>>(CodeStubAssembler::TheHoleConstant(&raw mut (*this).base.base)),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: ProxyGetPropertyFastPathDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_DataHandler(
        this: *mut Self,
        index: ProxyGetPropertyFastPathDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<DataHandler> {
        CodeAssembler::Parameter_DataHandler(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSProxy(
        this: *mut Self,
        index: ProxyGetPropertyFastPathDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<JSProxy> {
        CodeAssembler::Parameter_JSProxy(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Name(
        this: *mut Self,
        index: ProxyGetPropertyFastPathDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Name> {
        CodeAssembler::Parameter_Name(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSAny(
        this: *mut Self,
        index: ProxyGetPropertyFastPathDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<JSAny> {
        CodeAssembler::Parameter_JSAny(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        ProxiesCodeStubAssembler::ctor(this as *mut ProxiesCodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ProxiesCodeStubAssembler::dtor(this as *mut ProxiesCodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProxyGetPropertyFastPathAssembler_GenerateProxyGetPropertyFastPathImpl_Lambda_490 {
    pub proxy_handler_obj: *mut TNode<HeapObject>,
}

impl ProxyGetPropertyFastPathAssembler_GenerateProxyGetPropertyFastPathImpl_Lambda_490 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<HeapObject> { *(*this).proxy_handler_obj }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProxyGetPropertyFastPathAssembler_GenerateProxyGetPropertyFastPathImpl_Lambda_491 {
    pub this_: *mut ProxyGetPropertyFastPathAssembler,
    pub proxy_handler_obj: *mut TNode<HeapObject>,
}

impl ProxyGetPropertyFastPathAssembler_GenerateProxyGetPropertyFastPathImpl_Lambda_491 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<HeapObject> {
        CodeStubAssembler::LoadFastProperties(
            &raw mut (*(*this).this_).base.base,
            <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_JSReceiver(
                &mut CodeAssembler::Cast_T::<HeapObject>(
                    &raw mut (*(*this).this_).base.base.base_CodeAssembler,
                    *(*this).proxy_handler_obj,
                    rt::EMPTY.as_ptr(),
                ),
            ),
            true,
        )
    }
}

impl Generate {
    pub unsafe fn ProxyGetPropertyTrapResultLazyDeoptContinuation(state: *mut CodeAssemblerState) {
        rt::local!(assembler, ProxyGetPropertyTrapResultLazyDeoptContinuationAssembler);
        ProxyGetPropertyTrapResultLazyDeoptContinuationAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ProxyGetPropertyTrapResultLazyDeoptContinuation".as_ptr(),
            c"../../src/builtins/builtins-proxy-gen.cc".as_ptr(),
            547,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            &raw mut (*assembler).base.base,
            builtin::ProxyGetPropertyTrapResultLazyDeoptContinuation,
        );
        ProxyGetPropertyTrapResultLazyDeoptContinuationAssembler::GenerateProxyGetPropertyTrapResultLazyDeoptContinuationImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProxyGetPropertyTrapResultLazyDeoptContinuationAssembler {
    pub base: ProxiesCodeStubAssembler,
}

impl rt::Destroy for ProxyGetPropertyTrapResultLazyDeoptContinuationAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ProxyGetPropertyTrapResultLazyDeoptContinuationAssembler) {
        ProxyGetPropertyTrapResultLazyDeoptContinuationAssembler::dtor(this)
    }
}

impl ProxyGetPropertyTrapResultLazyDeoptContinuationAssembler {
    pub unsafe fn GenerateProxyGetPropertyTrapResultLazyDeoptContinuationImpl(this: *mut Self) {
        let context = Self::Parameter_Context(
            this,
            ProxyGetPropertyTrapResultLazyDeoptContinuationDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c34bb.p() }),
        );
        let target = Self::Parameter_JSReceiver(
            this,
            ProxyGetPropertyTrapResultLazyDeoptContinuationDescriptor::kTarget,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_eee4b.p() }),
        );
        let key = Self::Parameter_JSAny(
            this,
            ProxyGetPropertyTrapResultLazyDeoptContinuationDescriptor::kKey,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c24c4.p() }),
        );
        let trap_result = Self::Parameter_Object(
            this,
            ProxyGetPropertyTrapResultLazyDeoptContinuationDescriptor::kTrapResult,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_862b1.p() }),
        );
        let name = <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Name(&mut CodeAssembler::Cast_T::<Object>(
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssembler::CallBuiltin::<JSAny>(
                &raw mut (*this).base.base.base_CodeAssembler,
                builtin::ToName,
                TNode::<Object>::new_T::<Context>(context),
                key,
            ),
            rt::EMPTY.as_ptr(),
        ));
        ProxiesCodeStubAssembler::CheckGetSetTrapResult_AccessKind(
            this as *mut ProxiesCodeStubAssembler,
            context,
            target,
            name,
            trap_result,
            JSProxy::kGet,
        );
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base.base_CodeAssembler, trap_result);
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: ProxyGetPropertyTrapResultLazyDeoptContinuationDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSReceiver(
        this: *mut Self,
        index: ProxyGetPropertyTrapResultLazyDeoptContinuationDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<JSReceiver> {
        CodeAssembler::Parameter_JSReceiver(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: ProxyGetPropertyTrapResultLazyDeoptContinuationDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSAny(
        this: *mut Self,
        index: ProxyGetPropertyTrapResultLazyDeoptContinuationDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<JSAny> {
        CodeAssembler::Parameter_JSAny(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        ProxiesCodeStubAssembler::ctor(this as *mut ProxiesCodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ProxiesCodeStubAssembler::dtor(this as *mut ProxiesCodeStubAssembler); }
}

impl Generate {
    pub unsafe fn ProxySetPropertyTrapResultLazyDeoptContinuation(state: *mut CodeAssemblerState) {
        rt::local!(assembler, ProxySetPropertyTrapResultLazyDeoptContinuationAssembler);
        ProxySetPropertyTrapResultLazyDeoptContinuationAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ProxySetPropertyTrapResultLazyDeoptContinuation".as_ptr(),
            c"../../src/builtins/builtins-proxy-gen.cc".as_ptr(),
            559,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            &raw mut (*assembler).base.base,
            builtin::ProxySetPropertyTrapResultLazyDeoptContinuation,
        );
        ProxySetPropertyTrapResultLazyDeoptContinuationAssembler::GenerateProxySetPropertyTrapResultLazyDeoptContinuationImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProxySetPropertyTrapResultLazyDeoptContinuationAssembler {
    pub base: ProxiesCodeStubAssembler,
}

impl rt::Destroy for ProxySetPropertyTrapResultLazyDeoptContinuationAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ProxySetPropertyTrapResultLazyDeoptContinuationAssembler) {
        ProxySetPropertyTrapResultLazyDeoptContinuationAssembler::dtor(this)
    }
}

impl ProxySetPropertyTrapResultLazyDeoptContinuationAssembler {
    pub unsafe fn GenerateProxySetPropertyTrapResultLazyDeoptContinuationImpl(this: *mut Self) {
        let context = Self::Parameter_Context(
            this,
            ProxySetPropertyTrapResultLazyDeoptContinuationDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_7e27d.p() }),
        );
        let target = Self::Parameter_JSReceiver(
            this,
            ProxySetPropertyTrapResultLazyDeoptContinuationDescriptor::kTarget,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_17dcc.p() }),
        );
        let key = Self::Parameter_JSAny(
            this,
            ProxySetPropertyTrapResultLazyDeoptContinuationDescriptor::kKey,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_649ca.p() }),
        );
        let value = Self::Parameter_Object(
            this,
            ProxySetPropertyTrapResultLazyDeoptContinuationDescriptor::kValue,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_260d5.p() }),
        );
        let language_mode = Self::Parameter_Smi(
            this,
            ProxySetPropertyTrapResultLazyDeoptContinuationDescriptor::kLanguageMode,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_e00bf.p() }),
        );
        let trap_result = Self::Parameter_Object(
            this,
            ProxySetPropertyTrapResultLazyDeoptContinuationDescriptor::kTrapResult,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ee886.p() }),
        );
        rt::local!(if_true, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_true,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_true = rt::guard(if_true);
        rt::local!(if_false, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_false,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_false = rt::guard(if_false);
        CodeStubAssembler::BranchIfToBooleanIsTrue(&raw mut (*this).base.base, trap_result, if_true, if_false);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, if_true);
        let name = <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Name(&mut CodeAssembler::Cast_T::<Object>(
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssembler::CallBuiltin::<JSAny>(
                &raw mut (*this).base.base.base_CodeAssembler,
                builtin::ToName,
                TNode::<Object>::new_T::<Context>(context),
                key,
            ),
            rt::EMPTY.as_ptr(),
        ));
        ProxiesCodeStubAssembler::CheckGetSetTrapResult_AccessKind(
            this as *mut ProxiesCodeStubAssembler,
            context,
            target,
            name,
            value,
            JSProxy::kSet,
        );
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base.base_CodeAssembler, value);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, if_false);
        {
            rt::local!(if_strict, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_strict,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kDeferred,
            );
            let _if_strict = rt::guard(if_strict);
            rt::local!(if_sloppy, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_sloppy,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_sloppy = rt::guard(if_sloppy);
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::SmiEqual(
                    &raw mut (*this).base.base,
                    language_mode,
                    CodeAssembler::SmiConstant_LanguageMode(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        language_mode::kStrict,
                    ),
                )),
                if_strict,
                if_sloppy,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(&raw mut (*this).base.base, if_strict);
            let name = <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Name(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssembler::CallBuiltin::<JSAny>(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    builtin::ToName,
                    TNode::<Object>::new_T::<Context>(context),
                    key,
                ),
                rt::EMPTY.as_ptr(),
            ));
            CodeStubAssembler::ThrowTypeError_optional_TNode_Object(
                &raw mut (*this).base.base,
                context,
                message_template::kProxyTrapReturnedFalsishFor,
                __Cr_optional_15d95::<TNode<Object>>::__Cr_new_T_389_224b1::<InternalizedString>(
                    CodeAssembler::HeapConstantNoHole::<InternalizedString>(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        FactoryBase::<Factory>::internal_set_string_62e8c(Isolate::factory(CodeAssembler::isolate(
                            &raw const (*this).base.base.base_CodeAssembler,
                        ))
                            as *mut FactoryBase<Factory>),
                    ),
                ),
                __Cr_optional_15d95::<TNode<Object>>::__Cr_new_T_389_224b1::<Name>(name),
                __Cr_optional_15d95::<TNode<Object>>::__Cr_new_nullopt_t_7c9c5(nullopt),
            );
            CodeStubAssembler::Bind(&raw mut (*this).base.base, if_sloppy);
            CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base.base_CodeAssembler, value);
        }
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: ProxySetPropertyTrapResultLazyDeoptContinuationDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSReceiver(
        this: *mut Self,
        index: ProxySetPropertyTrapResultLazyDeoptContinuationDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<JSReceiver> {
        CodeAssembler::Parameter_JSReceiver(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: ProxySetPropertyTrapResultLazyDeoptContinuationDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Smi(
        this: *mut Self,
        index: ProxySetPropertyTrapResultLazyDeoptContinuationDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Smi> {
        CodeAssembler::Parameter_Smi(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSAny(
        this: *mut Self,
        index: ProxySetPropertyTrapResultLazyDeoptContinuationDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<JSAny> {
        CodeAssembler::Parameter_JSAny(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        ProxiesCodeStubAssembler::ctor(this as *mut ProxiesCodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ProxiesCodeStubAssembler::dtor(this as *mut ProxiesCodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProxiesCodeStubAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for ProxiesCodeStubAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ProxiesCodeStubAssembler) { ProxiesCodeStubAssembler::dtor(this) }
}

impl ProxiesCodeStubAssembler {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    /// For Torque, which has no type for the enum.
    #[inline]
    pub unsafe fn CheckGetSetTrapResult(
        this: *mut Self,
        context: TNode<Context>,
        target: TNode<JSReceiver>,
        name: TNode<Name>,
        trap_result: TNode<Object>,
        access_kind: int31_t,
    ) {
        Self::CheckGetSetTrapResult_AccessKind(
            this,
            context,
            target,
            name,
            trap_result,
            access_kind.to_i32() as JSProxy_AccessKind,
        );
    }
}

pub type ProxiesCodeStubAssembler_ProxyRevokeFunctionContextSlot = u32;
impl ProxiesCodeStubAssembler {
    pub const kProxySlot: ProxiesCodeStubAssembler_ProxyRevokeFunctionContextSlot = Context::MIN_CONTEXT_SLOTS;
    pub const kProxyContextLength: ProxiesCodeStubAssembler_ProxyRevokeFunctionContextSlot = Self::kProxySlot + 1;
}
