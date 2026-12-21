// Copyright 2016 the V8 project authors. All rights reserved.
// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-proxy-gen.cc, src/builtins/builtins-proxy-gen.h

use crate::builtin_definitions::builtin;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::functional::function_3;
use crate::lib::optional::{NULLOPT, optional_3};
use crate::lib::source_location::source_location;
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_6, BitField};
use crate::src::base::flags::Flags;
use crate::src::builtins::builtins::{Builtins, Generate};
use crate::src::builtins::builtins_array_gen::Parameter;
use crate::src::builtins::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_1008_VALUE, SOURCE_LOCATION_IMPL_1021_VALUE, SOURCE_LOCATION_IMPL_1202_VALUE,
    SOURCE_LOCATION_IMPL_123_VALUE, SOURCE_LOCATION_IMPL_1268_VALUE, SOURCE_LOCATION_IMPL_139_VALUE,
    SOURCE_LOCATION_IMPL_1436_VALUE, SOURCE_LOCATION_IMPL_1516_VALUE, SOURCE_LOCATION_IMPL_1541_VALUE,
    SOURCE_LOCATION_IMPL_1545_VALUE, SOURCE_LOCATION_IMPL_1633_VALUE, SOURCE_LOCATION_IMPL_1716_VALUE,
    SOURCE_LOCATION_IMPL_1744_VALUE, SOURCE_LOCATION_IMPL_1748_VALUE, SOURCE_LOCATION_IMPL_1792_VALUE,
    SOURCE_LOCATION_IMPL_1804_VALUE, SOURCE_LOCATION_IMPL_1935_VALUE, SOURCE_LOCATION_IMPL_1960_VALUE,
    SOURCE_LOCATION_IMPL_2014_VALUE, SOURCE_LOCATION_IMPL_2025_VALUE, SOURCE_LOCATION_IMPL_2042_VALUE,
    SOURCE_LOCATION_IMPL_266_VALUE, SOURCE_LOCATION_IMPL_27_VALUE, SOURCE_LOCATION_IMPL_335_VALUE,
    SOURCE_LOCATION_IMPL_365_VALUE, SOURCE_LOCATION_IMPL_533_VALUE, SOURCE_LOCATION_IMPL_622_VALUE,
    SOURCE_LOCATION_IMPL_897_VALUE, SOURCE_LOCATION_IMPL_913_VALUE, SOURCE_LOCATION_IMPL_931_VALUE,
    SOURCE_LOCATION_IMPL_972_VALUE, SOURCE_LOCATION_IMPL_981_VALUE,
};
use crate::src::builtins::copies::src::codegen::tnode::{
    MACHINE_REPRESENTATION_OF_VALUE, PHI_MACHINE_REPRESENTATION_OF_HEAP_OBJECT, PHI_MACHINE_REPRESENTATION_OF_MAP,
};
use crate::src::codegen::code_stub_assembler::{
    AllocationFlag, CodeStubArguments, CodeStubAssembler, ExpectedReceiverMode, GetOwnPropertyMode, SameValueMode,
};
use crate::src::codegen::interface_descriptors::{
    ArrayIncludesHoleyDoublesDescriptorParameterIndices_9, CallTrampolineDescriptorParameterIndices,
    JSTrampolineDescriptorParameterIndices, ProxyGetPropertyTrapResultLazyDeoptContinuationDescriptorParameterIndices,
    ProxySetPropertyTrapResultLazyDeoptContinuationDescriptorParameterIndices,
};
use crate::src::codegen::tnode::{
    Int32T, IntPtrT, MACHINE_REPRESENTATION_OF_VALUE_2, MachineRepresentationOf, PHI_MACHINE_REPRESENTATION_OF,
    PHI_MACHINE_REPRESENTATION_OF_OBJECT, RawPtrT, TNode, Uint32T, Word32T,
};
use crate::src::common::globals::{BranchHint, ConvertReceiverMode, GotoHint, LanguageMode, TAGGED_SIZE, int31_t};
use crate::src::common::message_template::MessageTemplate;
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerLabel, CodeAssemblerLabelType, CodeAssemblerState, TypedCodeAssemblerVariable, cast,
};
use crate::src::handles::handles::Handle_2;
use crate::src::ic::accessor_assembler::AccessorAssembler;
use crate::src::ic::handler_configuration::LoadHandler;
use crate::src::objects::contexts::{Context, ContextField, NativeContext};
use crate::src::objects::data_handler::DataHandler;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::js_proxy::{AccessKind, JSProxy};
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::Null;
use crate::src::objects::property_details::PropertyDetails;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::InternalizedString;
use crate::src::objects::struct_::AccessorPair;
use crate::src::objects::union::{JSAny, MaybeObject, Union};
use crate::src::roots::roots::RootIndex;
use crate::src::runtime::runtime::FunctionId;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProxiesCodeStubAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(ProxiesCodeStubAssembler, base: CodeStubAssembler);

impl ProxiesCodeStubAssembler {
    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

pub type ProxyRevokeFunctionContextSlot = u32;
impl ProxiesCodeStubAssembler {
    pub const PROXY_SLOT: ProxyRevokeFunctionContextSlot = ContextField::MIN_CONTEXT_SLOTS as u32;
    pub const PROXY_CONTEXT_LENGTH: ProxyRevokeFunctionContextSlot = Self::PROXY_SLOT + 1;

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    /// For Torque, which has no type for the enum.
    #[inline]
    pub unsafe fn check_get_set_trap_result(
        &self,
        context: TNode<Context>,
        target: TNode<JSReceiver>,
        name: TNode<Name>,
        trap_result: TNode<Object>,
        access_kind: int31_t,
    ) {
        self.check_get_set_trap_result_access_kind(
            context,
            target,
            name,
            trap_result,
            AccessKind::from_raw(access_kind.to_i32() as u32),
        );
    }
}

impl rt::Destroy for ProxiesCodeStubAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ProxiesCodeStubAssembler) { ProxiesCodeStubAssembler::destroy(&*this) }
}

impl ProxiesCodeStubAssembler {
    pub unsafe fn allocate_proxy(
        &self,
        context: TNode<Context>,
        target: TNode<JSReceiver>,
        handler: TNode<JSReceiver>,
        flags: TNode<Int32T>,
    ) -> TNode<JSProxy> {
        rt::object!(
            TypedCodeAssemblerVariable<Map>,
            map = TypedCodeAssemblerVariable::<Map>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_MAP as u8 }>(
                self.base_code_assembler.p()
            )
        );
        rt::object!(
            callable_target =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            constructor_target =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            none_target =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            create_proxy =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        let native_context = self.load_native_context(context);
        self.branch_integral_t(
            TNode::from_t_node(self.is_callable(TNode::from_t_node_js_receiver(target))),
            callable_target,
            none_target,
            BranchHint::None,
        );
        self.bind(callable_target);
        // Every object that is a constructor is implicitly callable
        // so it's okay to nest this check here
        self.goto_if(
            TNode::from_t_node(self.is_constructor(TNode::from_t_node_js_receiver(target))),
            constructor_target,
            GotoHint::None,
        );
        map.assign(cast!(
            self,
            self.base_torque_generated_exported_macros_assembler.LoadContextElementNoCell_3(
                TNode::from_t_node_native_context(native_context),
                ContextField::PROXY_CALLABLE_MAP_INDEX as i32
            ),
            Object,
            Map
        ));
        self.goto(create_proxy);
        self.bind(constructor_target);
        map.assign(cast!(
            self,
            self.base_torque_generated_exported_macros_assembler.LoadContextElementNoCell_3(
                TNode::from_t_node_native_context(native_context),
                ContextField::PROXY_CONSTRUCTOR_MAP_INDEX as i32
            ),
            Object,
            Map
        ));
        self.goto(create_proxy);
        self.bind(none_target);
        map.assign(cast!(
            self,
            self.base_torque_generated_exported_macros_assembler.LoadContextElementNoCell_3(
                TNode::from_t_node_native_context(native_context),
                ContextField::PROXY_MAP_INDEX as i32
            ),
            Object,
            Map
        ));
        self.goto(create_proxy);
        self.bind(create_proxy);
        let proxy = self
            .allocate_i32(JSProxy::SIZE, <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None));
        self.store_map_no_write_barrier_map(proxy, map.value());
        let empty_dict = RootIndex::EmptyPropertyDictionary;
        self.store_object_field_root(proxy, offset_of!(JSProxy, base.properties_or_hash) as i32, empty_dict);
        self.store_object_field_no_write_barrier_i32::<JSReceiver, { MACHINE_REPRESENTATION_OF_VALUE_2 as u8 }>(
            proxy,
            offset_of!(JSProxy, target) as i32,
            target,
        );
        self.store_object_field_no_write_barrier_i32::<JSReceiver, { MACHINE_REPRESENTATION_OF_VALUE_2 as u8 }>(
            proxy,
            offset_of!(JSProxy, handler) as i32,
            handler,
        );
        self.store_object_field_no_write_barrier_i32::<Int32T, { MACHINE_REPRESENTATION_OF_VALUE as u8 }>(
            proxy,
            offset_of!(JSProxy, flags) as i32,
            flags,
        );
        cast!(self, proxy, HeapObject, JSProxy)
    }

    pub unsafe fn create_proxy_revoke_function_context(
        &self,
        proxy: TNode<JSProxy>,
        native_context: TNode<NativeContext>,
    ) -> TNode<Context> {
        let context = self
            .base_torque_generated_exported_macros_assembler
            .AllocateSyntheticFunctionContext(native_context, int31_t::new(Self::PROXY_CONTEXT_LENGTH as i32));
        self.store_context_element_no_write_barrier(
            context,
            Self::PROXY_SLOT as i32,
            TNode::from_t_node_js_proxy(proxy),
        );
        context
    }

    pub unsafe fn allocate_proxy_revoke_function(
        &self,
        context: TNode<Context>,
        proxy: TNode<JSProxy>,
    ) -> TNode<JSFunction> {
        let native_context = self.load_native_context(context);
        let proxy_context = self.create_proxy_revoke_function_context(proxy, native_context);
        self.allocate_root_function_with_context_root_index(
            RootIndex::ProxyRevokeSharedFun,
            proxy_context,
            optional_3::from_value_2(native_context),
        )
    }
}

impl Generate {
    pub unsafe fn CallProxy(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = CallProxyAssembler::construct(state));
        state.set_initial_debug_information(c"CallProxy".p(), c"../../src/builtins/builtins-proxy-gen.cc".p(), 95);
        assembler.emit_builtin_prolog(builtin::CallProxy);
        assembler.generate_call_proxy_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallProxyAssembler {
    pub base: ProxiesCodeStubAssembler,
}

rt::derives!(CallProxyAssembler, base: ProxiesCodeStubAssembler);

impl CallProxyAssembler {
    pub unsafe fn generate_call_proxy_impl(&self) {
        let argc = self.unchecked_parameter(CallTrampolineDescriptorParameterIndices::ActualArgumentsCount);
        let argc_ptr = self.change_int32_to_int_ptr(TNode::from_t_node_int32_t(argc));
        let proxy = self.parameter::<JSProxy>(
            CallTrampolineDescriptorParameterIndices::Function,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_335_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            CallTrampolineDescriptorParameterIndices::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1792_VALUE.p() }),
        );
        self.perform_stack_check(context);
        rt::object!(
            throw_proxy_handler_revoked =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            trap_undefined =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        // 1. Let handler be the value of the [[ProxyHandler]] internal slot of O.
        let handler = cast!(self, self.load_object_field(TNode::from_t_node_js_proxy(proxy), offset_of!(JSProxy, handler) as i32), Object, Union<Null, JSReceiver>);
        // 2. If handler is null, throw a TypeError exception.
        self.goto_if(
            TNode::from_t_node(self.is_null(
                TNode::from_t_node_null_union(handler),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_365_VALUE.p() }),
            )),
            throw_proxy_handler_revoked,
            GotoHint::None,
        );
        // 3. Assert: Type(handler) is Object.
        // 4. Let target be the value of the [[ProxyTarget]] internal slot of O.
        let target = self.load_object_field(TNode::from_t_node_js_proxy(proxy), offset_of!(JSProxy, target) as i32);
        // 5. Let trap be ? GetMethod(handler, "apply").
        // 6. If trap is undefined, then
        let trap_name = Handle_2::<Name>::from_handle(self.factory().apply_string());
        let trap = TNode::<Object>::from_t_node_js_any(self.get_method(
            context,
            TNode::from_t_node_null_union(handler),
            trap_name,
            trap_undefined,
        ));
        rt::local!(args = CodeStubArguments::construct(self.base.base.p(), argc_ptr));
        let receiver = args.get_receiver();
        // 7. Let argArray be CreateArrayFromList(argumentsList).
        let array = self.base_torque_generated_exported_macros_assembler.EmitFastNewAllArguments(
            self.unchecked_cast_t_node::<Context, Context>(context),
            self.unchecked_cast_t_node::<RawPtrT, RawPtrT>(self.load_frame_pointer()),
            self.unchecked_cast_t_node::<IntPtrT, IntPtrT>(args.get_length_without_receiver()),
        );
        // 8. Return Call(trap, handler, «target, thisArgument, argArray»).
        let result =
            TNode::<Object>::from_t_node_js_any(self.call_js_any_with_3_args::<Object, Object, JSAny, JSArray>(
                context,
                trap,
                TNode::from_t_node_null_union(handler),
                target,
                receiver,
                array,
            ));
        args.pop_and_return(cast!(self, result, Object, JSAny));
        self.bind(trap_undefined);
        // 6.a. Return Call(target, thisArgument, argumentsList).
        self.tail_call_builtin_with_2_args::<Object, Int32T>(
            Builtins::Call(ConvertReceiverMode::Any),
            TNode::from_t_node_context(context),
            target,
            argc,
        );
        self.bind(throw_proxy_handler_revoked);
        self.throw_type_error(context, MessageTemplate::ProxyRevoked, c"apply".p(), Ptr::null());
    }

    #[inline]
    pub unsafe fn destroy(&self) { ProxiesCodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { ProxiesCodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: CallTrampolineDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T> {
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(&self, index: CallTrampolineDescriptorParameterIndices) -> TNode<Int32T> {
        CodeAssembler::unchecked_parameter::<Int32T>(self, index as i32)
    }
}

impl rt::Destroy for CallProxyAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallProxyAssembler) { CallProxyAssembler::destroy(&*this) }
}

impl Generate {
    pub unsafe fn ConstructProxy(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = ConstructProxyAssembler::construct(state));
        state.set_initial_debug_information(
            c"ConstructProxy".p(),
            c"../../src/builtins/builtins-proxy-gen.cc".p(),
            149,
        );
        assembler.emit_builtin_prolog(builtin::ConstructProxy);
        assembler.generate_construct_proxy_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstructProxyAssembler {
    pub base: ProxiesCodeStubAssembler,
}

rt::derives!(ConstructProxyAssembler, base: ProxiesCodeStubAssembler);

impl ConstructProxyAssembler {
    pub unsafe fn generate_construct_proxy_impl(&self) {
        let argc = self.unchecked_parameter(JSTrampolineDescriptorParameterIndices::ActualArgumentsCount);
        let argc_ptr = self.change_int32_to_int_ptr(TNode::from_t_node_int32_t(argc));
        let proxy = self.parameter::<JSProxy>(
            JSTrampolineDescriptorParameterIndices::Target,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1008_VALUE.p() }),
        );
        let new_target = self.parameter::<Object>(
            JSTrampolineDescriptorParameterIndices::NewTarget,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_266_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            JSTrampolineDescriptorParameterIndices::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_972_VALUE.p() }),
        );
        self.perform_stack_check(context);
        rt::object!(
            throw_proxy_handler_revoked =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            trap_undefined =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            not_an_object =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        // 1. Let handler be the value of the [[ProxyHandler]] internal slot of O.
        let handler = cast!(self, self.load_object_field(TNode::from_t_node_js_proxy(proxy), offset_of!(JSProxy, handler) as i32), Object, Union<Null, JSReceiver>);
        // 2. If handler is null, throw a TypeError exception.
        self.goto_if(
            TNode::from_t_node(self.is_null(
                TNode::from_t_node_null_union(handler),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_533_VALUE.p() }),
            )),
            throw_proxy_handler_revoked,
            GotoHint::None,
        );
        // 3. Assert: Type(handler) is Object.
        // 4. Let target be the value of the [[ProxyTarget]] internal slot of O.
        let target = self.load_object_field(TNode::from_t_node_js_proxy(proxy), offset_of!(JSProxy, target) as i32);
        // 5. Let trap be ? GetMethod(handler, "construct").
        // 6. If trap is undefined, then
        let trap_name = Handle_2::<Name>::from_handle(self.factory().construct_string());
        let trap = TNode::<Object>::from_t_node_js_any(self.get_method(
            context,
            TNode::from_t_node_null_union(handler),
            trap_name,
            trap_undefined,
        ));
        rt::local!(args = CodeStubArguments::construct(self.base.base.p(), argc_ptr));
        // 7. Let argArray be CreateArrayFromList(argumentsList).
        let array = self.base_torque_generated_exported_macros_assembler.EmitFastNewAllArguments(
            self.unchecked_cast_t_node::<Context, Context>(context),
            self.unchecked_cast_t_node::<RawPtrT, RawPtrT>(self.load_frame_pointer()),
            self.unchecked_cast_t_node::<IntPtrT, IntPtrT>(args.get_length_without_receiver()),
        );
        // 8. Let newObj be ? Call(trap, handler, « target, argArray, newTarget »).
        let new_obj = self.call_js_any_with_3_args::<Object, Object, JSArray, Object>(
            context,
            trap,
            TNode::from_t_node_null_union(handler),
            target,
            array,
            new_target,
        );
        // 9. If Type(newObj) is not Object, throw a TypeError exception.
        self.goto_if(
            TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_js_any(new_obj))),
            not_an_object,
            GotoHint::None,
        );
        self.goto_if_not(
            TNode::from_t_node(self.js_any_is_not_primitive(cast!(self, new_obj, JSAny, HeapObject))),
            not_an_object,
            GotoHint::None,
        );
        // 10. Return newObj.
        args.pop_and_return(new_obj);
        self.bind(not_an_object);
        self.throw_type_error_object(
            context,
            MessageTemplate::ProxyConstructNonObject,
            optional_3::from_value_3::<_, JSAny>(new_obj),
            optional_3::from_nullopt_t(NULLOPT),
            optional_3::from_nullopt_t(NULLOPT),
        );
        self.bind(trap_undefined);
        // 6.a. Assert: target has a [[Construct]] internal method.
        // 6.b. Return ? Construct(target, argumentsList, newTarget).
        self.tail_call_builtin_with_3_args::<Object, Object, Int32T>(
            builtin::Construct,
            TNode::from_t_node_context(context),
            target,
            new_target,
            argc,
        );
        self.bind(throw_proxy_handler_revoked);
        self.throw_type_error(context, MessageTemplate::ProxyRevoked, c"construct".p(), Ptr::null());
    }

    #[inline]
    pub unsafe fn destroy(&self) { ProxiesCodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { ProxiesCodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: JSTrampolineDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T> {
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(&self, index: JSTrampolineDescriptorParameterIndices) -> TNode<Int32T> {
        CodeAssembler::unchecked_parameter::<Int32T>(self, index as i32)
    }
}

impl rt::Destroy for ConstructProxyAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ConstructProxyAssembler) { ConstructProxyAssembler::destroy(&*this) }
}

impl ProxiesCodeStubAssembler {
    pub unsafe fn check_get_set_trap_result_access_kind(
        &self,
        context: TNode<Context>,
        target: TNode<JSReceiver>,
        name: TNode<Name>,
        trap_result: TNode<Object>,
        access_kind: AccessKind,
    ) {
        // TODO(mslekova): Think of a better name for the trap_result param.
        let map = self.load_map(TNode::from_t_node_js_receiver(target));
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_value = TypedCodeAssemblerVariable::<Object>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 }>(
                self.base_code_assembler.p()
            )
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
        rt::object!(
            if_found_value =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            check_in_runtime =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            check_passed =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_name = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        let instance_type = self.load_map_instance_type(map);
        self.goto_if(
            TNode::from_t_node(self.is_unique_name_no_index(TNode::from_t_node_name(name))),
            if_name,
            GotoHint::None,
        );
        // This is an element if the hash field of the name has its index. The trap
        // may do what it wants with elements of the target that are configurable, or
        // that aren't there. Only dictionaries, frozen and sealed elements can have
        // others.
        let raw_hash_field = self.base_torque_generated_exported_macros_assembler.LoadNameRawHashField(name);
        self.goto_if(
            TNode::from_t_node(self.is_set_word32_with_mask(
                TNode::from_t_node_uint32_t(raw_hash_field),
                Name::DOES_NOT_CONTAIN_CACHED_ARRAY_INDEX_MASK,
            )),
            check_in_runtime,
            GotoHint::None,
        );
        self.goto_if(
            TNode::from_t_node(
                self.is_custom_elements_receiver_instance_type(TNode::from_t_node_uint16_t(instance_type)),
            ),
            check_in_runtime,
            GotoHint::None,
        );
        const {
            assert!(
                ElementsKind::HOLEY_NONEXTENSIBLE_ELEMENTS as i32 + 1 == ElementsKind::PACKED_SEALED_ELEMENTS as i32
            )
        };
        const { assert!((ElementsKind::PACKED_SEALED_ELEMENTS as i32) < ElementsKind::DICTIONARY_ELEMENTS as i32) };
        self.branch_integral_t(
            TNode::from_t_node(self.int32_less_than_or_equal(
                TNode::from_t_node_int32_t(self.load_map_elements_kind(map)),
                TNode::from_t_node_int32_t(self.int32_constant(ElementsKind::HOLEY_NONEXTENSIBLE_ELEMENTS as i32)),
            )),
            check_passed,
            check_in_runtime,
            BranchHint::None,
        );
        self.bind(if_name);
        self.try_get_own_property_uint32_t(
            context,
            TNode::from_t_node_js_receiver(target),
            target,
            map,
            TNode::from_t_node_uint16_t(instance_type),
            name,
            if_found_value,
            var_value,
            var_details,
            var_raw_value,
            check_passed,
            check_in_runtime,
            GetOwnPropertyMode::ReturnAccessorPair,
            ExpectedReceiverMode::ExpectingAnyReceiver,
        );
        self.bind(if_found_value);
        rt::object!(
            throw_non_configurable_data =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            throw_non_configurable_accessor =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            check_accessor =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            check_data =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        // If targetDesc is not undefined and targetDesc.[[Configurable]] is
        // false, then:
        self.goto_if_not(
            TNode::from_t_node(self.is_set_word32_with_mask(
                TNode::from_t_node_uint32_t(var_details.value()),
                PropertyDetails::ATTRIBUTES_DONT_DELETE_MASK as u32,
            )),
            check_passed,
            GotoHint::None,
        );
        // If is_data_descriptor(targetDesc) is true and
        // targetDesc.[[Writable]] is false, then:
        self.branch_if_accessor_pair(var_raw_value.value(), check_accessor, check_data);
        self.bind(check_data);
        let read_only = self.is_set_word32_with_mask(
            TNode::from_t_node_uint32_t(var_details.value()),
            PropertyDetails::ATTRIBUTES_READ_ONLY_MASK as u32,
        );
        self.goto_if_not(TNode::from_t_node(read_only), check_passed, GotoHint::None);
        // If SameValue(trapResult, targetDesc.[[Value]]) is false,
        // throw a type_error exception.
        self.branch_if_same_value(
            trap_result,
            var_value.value(),
            check_passed,
            throw_non_configurable_data,
            SameValueMode::Full,
        );
        self.bind(check_accessor);
        let accessor_pair = cast!(self, var_raw_value.value(), Object, HeapObject);
        if matches!(access_kind, AccessKind::Get) {
            rt::object!(
                continue_check =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
            );
            // 10.b. If is_accessor_descriptor(targetDesc) is true and
            // targetDesc.[[Get]] is undefined, then:
            let getter = self.load_accessor_pair_getter(cast!(self, accessor_pair, HeapObject, AccessorPair));
            // Here we check for null as well because if the getter was never
            // defined it's set as null.
            self.goto_if(
                TNode::from_t_node(self.is_undefined(
                    getter,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1541_VALUE.p() }),
                )),
                continue_check,
                GotoHint::None,
            );
            self.goto_if(
                TNode::from_t_node(self.is_null(
                    getter,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1935_VALUE.p() }),
                )),
                continue_check,
                GotoHint::None,
            );
            self.goto(check_passed);
            // 10.b.i. If trapResult is not undefined, throw a type_error exception.
            self.bind(continue_check);
            self.goto_if_not(
                TNode::from_t_node(self.is_undefined(
                    trap_result,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1268_VALUE.p() }),
                )),
                throw_non_configurable_accessor,
                GotoHint::None,
            );
        } else {
            // 11.b.i. If targetDesc.[[Set]] is undefined, throw a type_error
            // exception.
            let setter = self.load_accessor_pair_setter(cast!(self, accessor_pair, HeapObject, AccessorPair));
            self.goto_if(
                TNode::from_t_node(self.is_undefined(
                    setter,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_622_VALUE.p() }),
                )),
                throw_non_configurable_accessor,
                GotoHint::None,
            );
            self.goto_if(
                TNode::from_t_node(self.is_null(
                    setter,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1633_VALUE.p() }),
                )),
                throw_non_configurable_accessor,
                GotoHint::None,
            );
        }
        self.goto(check_passed);
        self.bind(throw_non_configurable_data);
        if matches!(access_kind, AccessKind::Get) {
            self.throw_type_error_object(
                context,
                MessageTemplate::ProxyGetNonConfigurableData,
                optional_3::from_value_3::<_, Name>(name),
                optional_3::from_value(var_value.value()),
                optional_3::from_value_2(trap_result),
            );
        } else {
            self.throw_type_error_object(
                context,
                MessageTemplate::ProxySetFrozenData,
                optional_3::from_value_3::<_, Name>(name),
                optional_3::from_nullopt_t(NULLOPT),
                optional_3::from_nullopt_t(NULLOPT),
            );
        }
        self.bind(throw_non_configurable_accessor);
        if matches!(access_kind, AccessKind::Get) {
            self.throw_type_error_object(
                context,
                MessageTemplate::ProxyGetNonConfigurableAccessor,
                optional_3::from_value_3::<_, Name>(name),
                optional_3::from_value_2(trap_result),
                optional_3::from_nullopt_t(NULLOPT),
            );
        } else {
            self.throw_type_error_object(
                context,
                MessageTemplate::ProxySetFrozenAccessor,
                optional_3::from_value_3::<_, Name>(name),
                optional_3::from_nullopt_t(NULLOPT),
                optional_3::from_nullopt_t(NULLOPT),
            );
        }
        self.bind(check_in_runtime);
        self.call_runtime_t_node_t_node::<Name, JSReceiver, Smi>(
            FunctionId::CheckProxyGetSetTrapResult,
            TNode::from_t_node_context(context),
            name,
            target,
            trap_result,
            self.smi_constant_access_kind(access_kind),
        );
        self.goto(check_passed);
        self.bind(check_passed);
    }

    pub unsafe fn check_has_trap_result(&self, context: TNode<Context>, target: TNode<JSReceiver>, name: TNode<Name>) {
        let target_map = self.load_map(TNode::from_t_node_js_receiver(target));
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_value = TypedCodeAssemblerVariable::<Object>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 }>(
                self.base_code_assembler.p()
            )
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
        rt::object!(
            if_found_value =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            throw_non_configurable =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            throw_non_extensible =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            check_passed =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            check_in_runtime =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        // 9.a. Let targetDesc be ? target.[[GetOwnProperty]](P).
        self.goto_if_not(
            TNode::from_t_node(self.is_unique_name_no_index(TNode::from_t_node_name(name))),
            check_in_runtime,
            GotoHint::None,
        );
        let instance_type = self.load_instance_type(TNode::from_t_node_js_receiver(target));
        self.try_get_own_property_uint32_t(
            context,
            TNode::from_t_node_js_receiver(target),
            target,
            target_map,
            TNode::from_t_node_uint16_t(instance_type),
            name,
            if_found_value,
            var_value,
            var_details,
            var_raw_value,
            check_passed,
            check_in_runtime,
            GetOwnPropertyMode::ReturnAccessorPair,
            ExpectedReceiverMode::ExpectingAnyReceiver,
        );
        // 9.b. If targetDesc is not undefined, then (see 9.b.i. below).
        self.bind(if_found_value);
        // 9.b.i. If targetDesc.[[Configurable]] is false, throw a type_error
        // exception.
        let non_configurable = self.is_set_word32_with_mask(
            TNode::from_t_node_uint32_t(var_details.value()),
            PropertyDetails::ATTRIBUTES_DONT_DELETE_MASK as u32,
        );
        self.goto_if(TNode::from_t_node(non_configurable), throw_non_configurable, GotoHint::None);
        // 9.b.ii. Let extensibleTarget be ? IsExtensible(target).
        let target_extensible = self.is_extensible_map(target_map);
        // 9.b.iii. If extensibleTarget is false, throw a type_error exception.
        self.goto_if_not(TNode::from_t_node(target_extensible), throw_non_extensible, GotoHint::None);
        self.goto(check_passed);
        self.bind(throw_non_configurable);
        self.throw_type_error_object(
            context,
            MessageTemplate::ProxyHasNonConfigurable,
            optional_3::from_value_3::<_, Name>(name),
            optional_3::from_nullopt_t(NULLOPT),
            optional_3::from_nullopt_t(NULLOPT),
        );
        self.bind(throw_non_extensible);
        self.throw_type_error_object(
            context,
            MessageTemplate::ProxyHasNonExtensible,
            optional_3::from_value_3::<_, Name>(name),
            optional_3::from_nullopt_t(NULLOPT),
            optional_3::from_nullopt_t(NULLOPT),
        );
        self.bind(check_in_runtime);
        self.call_runtime_with_2_args_2::<Object, Name, JSReceiver>(
            FunctionId::CheckProxyHasTrapResult,
            TNode::from_t_node_context(context),
            name,
            target,
        );
        self.goto(check_passed);
        self.bind(check_passed);
    }

    pub unsafe fn check_delete_trap_result(
        &self,
        context: TNode<Context>,
        target: TNode<JSReceiver>,
        name: TNode<Name>,
    ) {
        let target_map = self.load_map(TNode::from_t_node_js_receiver(target));
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_value = TypedCodeAssemblerVariable::<Object>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 }>(
                self.base_code_assembler.p()
            )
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
        rt::object!(
            if_found_value =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            throw_non_configurable =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            throw_non_extensible =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            check_passed =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            check_in_runtime =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        // 10. Let targetDesc be ? target.[[GetOwnProperty]](P).
        self.goto_if_not(
            TNode::from_t_node(self.is_unique_name_no_index(TNode::from_t_node_name(name))),
            check_in_runtime,
            GotoHint::None,
        );
        let instance_type = self.load_instance_type(TNode::from_t_node_js_receiver(target));
        self.try_get_own_property_uint32_t(
            context,
            TNode::from_t_node_js_receiver(target),
            target,
            target_map,
            TNode::from_t_node_uint16_t(instance_type),
            name,
            if_found_value,
            var_value,
            var_details,
            var_raw_value,
            check_passed,
            check_in_runtime,
            GetOwnPropertyMode::ReturnAccessorPair,
            ExpectedReceiverMode::ExpectingAnyReceiver,
        );
        // 11. If targetDesc is undefined, return true.
        self.bind(if_found_value);
        // 12. If targetDesc.[[Configurable]] is false, throw a TypeError exception.
        let non_configurable = self.is_set_word32_with_mask(
            TNode::from_t_node_uint32_t(var_details.value()),
            PropertyDetails::ATTRIBUTES_DONT_DELETE_MASK as u32,
        );
        self.goto_if(TNode::from_t_node(non_configurable), throw_non_configurable, GotoHint::None);
        // 13. Let extensibleTarget be ? IsExtensible(target).
        let target_extensible = self.is_extensible_map(target_map);
        // 14. If extensibleTarget is false, throw a TypeError exception.
        self.goto_if_not(TNode::from_t_node(target_extensible), throw_non_extensible, GotoHint::None);
        self.goto(check_passed);
        self.bind(throw_non_configurable);
        self.throw_type_error_object(
            context,
            MessageTemplate::ProxyDeletePropertyNonConfigurable,
            optional_3::from_value_3::<_, Name>(name),
            optional_3::from_nullopt_t(NULLOPT),
            optional_3::from_nullopt_t(NULLOPT),
        );
        self.bind(throw_non_extensible);
        self.throw_type_error_object(
            context,
            MessageTemplate::ProxyDeletePropertyNonExtensible,
            optional_3::from_value_3::<_, Name>(name),
            optional_3::from_nullopt_t(NULLOPT),
            optional_3::from_nullopt_t(NULLOPT),
        );
        self.bind(check_in_runtime);
        self.call_runtime_with_2_args_2::<Object, Name, JSReceiver>(
            FunctionId::CheckProxyDeleteTrapResult,
            TNode::from_t_node_context(context),
            name,
            target,
        );
        self.goto(check_passed);
        self.bind(check_passed);
    }
}

impl Generate {
    pub unsafe fn ProxyGetPropertyFastPath(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = ProxyGetPropertyFastPathAssembler::construct(state));
        state.set_initial_debug_information(
            c"ProxyGetPropertyFastPath".p(),
            c"../../src/builtins/builtins-proxy-gen.cc".p(),
            452,
        );
        assembler.emit_builtin_prolog(builtin::ProxyGetPropertyFastPath);
        assembler.generate_proxy_get_property_fast_path_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProxyGetPropertyFastPathAssembler {
    pub base: ProxiesCodeStubAssembler,
}

rt::derives!(ProxyGetPropertyFastPathAssembler, base: ProxiesCodeStubAssembler);

impl ProxyGetPropertyFastPathAssembler {
    pub unsafe fn generate_proxy_get_property_fast_path_impl(&self) {
        let proxy = self.parameter::<JSProxy>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_9::Proxy,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_27_VALUE.p() }),
        );
        let name = self.parameter::<Name>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_9::Name,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2025_VALUE.p() }),
        );
        let receiver = self.parameter::<JSAny>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_9::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_981_VALUE.p() }),
        );
        let handler = self.parameter::<DataHandler>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_9::Handler,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_123_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_9::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_897_VALUE.p() }),
        );
        rt::object!(accessors = AccessorAssembler::construct(self.state()));
        rt::object!(
            miss = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        // Map checks on target. If the target changes shape the property might have
        // become non-configurable which needs more checking.
        // TODO(olivf): Support a relaxed mode where we can do the required checks
        // from LoadIC::compute_handler dynamically here instead.
        let target = cast!(
            self,
            self.load_object_field(TNode::from_t_node_js_proxy(proxy), offset_of!(JSProxy, target) as i32),
            Object,
            HeapObject
        );
        self.goto_if(
            TNode::from_t_node(self.tagged_equal(
                TNode::from_t_node_heap_object(target),
                TNode::from_t_node_null_read_only(self.null_constant()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1748_VALUE.p() }),
            )),
            miss,
            GotoHint::None,
        );
        let maybe_target_check_map =
            accessors.load_handler_data_field(handler, LoadHandler::PROXY_TARGET_MAP_DATA_INDEX);
        self.goto_if(TNode::from_t_node(self.is_cleared(maybe_target_check_map)), miss, GotoHint::None);
        let target_check_map = cast!(self, self.get_heap_object_assume_weak(maybe_target_check_map), HeapObject, Map);
        let target_map = self.load_map(target);
        self.goto_if_not(
            TNode::from_t_node(self.tagged_equal(
                TNode::from_t_node_map(target_check_map),
                TNode::from_t_node_map(target_map),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1744_VALUE.p() }),
            )),
            miss,
            GotoHint::None,
        );
        // LoadIC
        let proxy_handler_obj = cast!(
            self,
            self.load_object_field(TNode::from_t_node_js_proxy(proxy), offset_of!(JSProxy, handler) as i32),
            Object,
            HeapObject
        );
        let maybe_load_ic_map = self.load_maybe_weak_object_field(
            TNode::<HeapObject>::from_t_node_data_handler(handler),
            DataHandler::offset_of(LoadHandler::PROXY_HANDLER_MAP_DATA_INDEX - 1),
        );
        let load_ic_handler = TNode::<Word32T>::from_t_node_int32_t(self.smi_to_int32(cast!(
            self,
            self.load_maybe_weak_object_field(
                TNode::<HeapObject>::from_t_node_data_handler(handler),
                DataHandler::offset_of(LoadHandler::PROXY_GET_SMI_HANDLER_DATA_INDEX - 1)
            ),
            MaybeObject,
            Smi
        )));
        self.goto_if(TNode::from_t_node(self.is_cleared(maybe_load_ic_map)), miss, GotoHint::None);
        let load_ic_map = cast!(self, self.get_heap_object_assume_weak(maybe_load_ic_map), HeapObject, Map);
        let handler_map = self.load_map(proxy_handler_obj);
        self.goto_if_not(
            TNode::from_t_node(self.tagged_equal(
                TNode::from_t_node_map(load_ic_map),
                TNode::from_t_node_map(handler_map),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2014_VALUE.p() }),
            )),
            miss,
            GotoHint::None,
        );
        // Inline handle_load_field
        let offset_in_words = self.signed_word_t(TNode::from_t_node_uint_ptr_t(self.decode_word_from_word32::<u32, 6, 11, u32, { BIT_FIELD_SHIFT_6 }, { BitField::<u32, 6, 11, u32>::MASK_U32 }>(load_ic_handler)));
        let offset = self.int_ptr_mul(offset_in_words, self.int_ptr_constant(TAGGED_SIZE as isize));
        let is_inobject = self.is_set_word32::<{ <BitField<bool, 17, 1>>::MASK_BOOL }>(load_ic_handler);
        let property_storage = self.select::<HeapObject, { PHI_MACHINE_REPRESENTATION_OF_HEAP_OBJECT as u8 }>(
            is_inobject,
            Ptr::to(&mut rt::scoped::<function_3<TNode<HeapObject>>>(rt::function!(move || proxy_handler_obj)).0),
            Ptr::to(
                &mut rt::scoped::<function_3<TNode<HeapObject>>>(rt::function!(
                    move || self.load_fast_properties(cast!(self, proxy_handler_obj, HeapObject, JSReceiver), true)
                ))
                .0,
            ),
            BranchHint::None,
        );
        self.goto_if(
            TNode::from_t_node(self.is_set_word32::<{ <BitField<bool, 18, 1>>::MASK_BOOL }>(load_ic_handler)),
            miss,
            GotoHint::None,
        );
        let trap = self.load_object_field_int_ptr_t(property_storage, offset);
        // CallIC
        {
            let maybe_call_ic_target = self.load_maybe_weak_object_field(
                TNode::<HeapObject>::from_t_node_data_handler(handler),
                DataHandler::offset_of(LoadHandler::PROXY_TRAP_METHOD_DATA_INDEX - 1),
            );
            self.goto_if(TNode::from_t_node(self.is_cleared(maybe_call_ic_target)), miss, GotoHint::None);
            let call_ic_target =
                TNode::<Object>::from_t_node_heap_object(self.get_heap_object_assume_weak(maybe_call_ic_target));
            self.goto_if_not(
                TNode::from_t_node(self.tagged_equal(
                    TNode::from_t_node_object(call_ic_target),
                    TNode::from_t_node_object(trap),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1202_VALUE.p() }),
                )),
                miss,
                GotoHint::None,
            );
            let counter = cast!(
                self,
                self.load_maybe_weak_object_field(
                    TNode::<HeapObject>::from_t_node_data_handler(handler),
                    DataHandler::offset_of(LoadHandler::PROXY_COUNTER_DATA_INDEX - 1)
                ),
                MaybeObject,
                Smi
            );
            rt::object!(
                done_increment =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            self.goto_if(
                TNode::from_t_node(self.smi_equal(counter, self.smi_constant_i32(Smi::MAX_VALUE))),
                done_increment,
                GotoHint::None,
            );
            let new_counter = self.smi_add(counter, self.smi_constant_i32(1));
            // DataHandler fields are 1-indexed for DataHandler::offset_of, so
            // subtract 1.
            self.store_object_field_no_write_barrier_i32::<Smi, { MachineRepresentationOf::<Smi>::VALUE as u8 }>(
                TNode::<HeapObject>::from_t_node_data_handler(handler),
                DataHandler::offset_of(LoadHandler::PROXY_COUNTER_DATA_INDEX - 1),
                new_counter,
            );
            self.goto(done_increment);
            self.bind(done_increment);
            let trap_function = cast!(self, trap, Object, JSFunction);
            let proxy_receiver = cast!(self, proxy_handler_obj, HeapObject, JSAny);
            let target_any = cast!(self, target, HeapObject, JSAny);
            let result = TNode::<Object>::from_t_node_js_any(self.call_function_js_any(
                context,
                trap_function,
                ConvertReceiverMode::NotNullOrUndefined,
                proxy_receiver,
                target_any,
                name,
                receiver,
            ));
            rt::object!(
                check_result =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
            );
            let new_target_map = self.load_map(target);
            self.goto_if_not(
                TNode::from_t_node(self.tagged_equal(
                    TNode::from_t_node_map(target_check_map),
                    TNode::from_t_node_map(new_target_map),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_931_VALUE.p() }),
                )),
                check_result,
                GotoHint::None,
            );
            self.return_(result);
            self.bind(check_result);
            self.check_get_set_trap_result_access_kind(
                context,
                cast!(self, target, HeapObject, JSReceiver),
                name,
                result,
                AccessKind::Get,
            );
            self.return_(result);
        }
        self.bind(miss);
        self.return_(TNode::from_t_node_the_hole_read_only(self.the_hole_constant()));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ProxiesCodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_9,
        loc: SourceLocation,
    ) -> TNode<T> {
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { ProxiesCodeStubAssembler::construct(self, state); }
}

impl rt::Destroy for ProxyGetPropertyFastPathAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ProxyGetPropertyFastPathAssembler) {
        ProxyGetPropertyFastPathAssembler::destroy(&*this)
    }
}

impl Generate {
    pub unsafe fn ProxyGetPropertyTrapResultLazyDeoptContinuation(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = ProxyGetPropertyTrapResultLazyDeoptContinuationAssembler::construct(state));
        state.set_initial_debug_information(
            c"ProxyGetPropertyTrapResultLazyDeoptContinuation".p(),
            c"../../src/builtins/builtins-proxy-gen.cc".p(),
            566,
        );
        assembler.emit_builtin_prolog(builtin::ProxyGetPropertyTrapResultLazyDeoptContinuation);
        assembler.generate_proxy_get_property_trap_result_lazy_deopt_continuation_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProxyGetPropertyTrapResultLazyDeoptContinuationAssembler {
    pub base: ProxiesCodeStubAssembler,
}

rt::derives!(ProxyGetPropertyTrapResultLazyDeoptContinuationAssembler, base: ProxiesCodeStubAssembler);

impl ProxyGetPropertyTrapResultLazyDeoptContinuationAssembler {
    pub unsafe fn generate_proxy_get_property_trap_result_lazy_deopt_continuation_impl(&self) {
        let context = self.parameter::<Context>(
            ProxyGetPropertyTrapResultLazyDeoptContinuationDescriptorParameterIndices::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_139_VALUE.p() }),
        );
        let target = self.parameter::<JSReceiver>(
            ProxyGetPropertyTrapResultLazyDeoptContinuationDescriptorParameterIndices::Target,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1516_VALUE.p() }),
        );
        let key = self.parameter::<JSAny>(
            ProxyGetPropertyTrapResultLazyDeoptContinuationDescriptorParameterIndices::Key,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1804_VALUE.p() }),
        );
        let trap_result = self.parameter::<Object>(
            ProxyGetPropertyTrapResultLazyDeoptContinuationDescriptorParameterIndices::TrapResult,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1716_VALUE.p() }),
        );
        let name = cast!(
            self,
            self.call_builtin_with_arg::<Object, JSAny>(builtin::ToName, TNode::from_t_node_context(context), key),
            Object,
            Name
        );
        self.check_get_set_trap_result_access_kind(context, target, name, trap_result, AccessKind::Get);
        self.return_(trap_result);
    }

    #[inline]
    pub unsafe fn destroy(&self) { ProxiesCodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: ProxyGetPropertyTrapResultLazyDeoptContinuationDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T> {
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { ProxiesCodeStubAssembler::construct(self, state); }
}

impl rt::Destroy for ProxyGetPropertyTrapResultLazyDeoptContinuationAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ProxyGetPropertyTrapResultLazyDeoptContinuationAssembler) {
        ProxyGetPropertyTrapResultLazyDeoptContinuationAssembler::destroy(&*this)
    }
}

impl Generate {
    pub unsafe fn ProxySetPropertyTrapResultLazyDeoptContinuation(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = ProxySetPropertyTrapResultLazyDeoptContinuationAssembler::construct(state));
        state.set_initial_debug_information(
            c"ProxySetPropertyTrapResultLazyDeoptContinuation".p(),
            c"../../src/builtins/builtins-proxy-gen.cc".p(),
            578,
        );
        assembler.emit_builtin_prolog(builtin::ProxySetPropertyTrapResultLazyDeoptContinuation);
        assembler.generate_proxy_set_property_trap_result_lazy_deopt_continuation_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProxySetPropertyTrapResultLazyDeoptContinuationAssembler {
    pub base: ProxiesCodeStubAssembler,
}

rt::derives!(ProxySetPropertyTrapResultLazyDeoptContinuationAssembler, base: ProxiesCodeStubAssembler);

impl ProxySetPropertyTrapResultLazyDeoptContinuationAssembler {
    pub unsafe fn generate_proxy_set_property_trap_result_lazy_deopt_continuation_impl(&self) {
        let context = self.parameter::<Context>(
            ProxySetPropertyTrapResultLazyDeoptContinuationDescriptorParameterIndices::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1436_VALUE.p() }),
        );
        let target = self.parameter::<JSReceiver>(
            ProxySetPropertyTrapResultLazyDeoptContinuationDescriptorParameterIndices::Target,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_913_VALUE.p() }),
        );
        let key = self.parameter::<JSAny>(
            ProxySetPropertyTrapResultLazyDeoptContinuationDescriptorParameterIndices::Key,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1021_VALUE.p() }),
        );
        let value = self.parameter::<Object>(
            ProxySetPropertyTrapResultLazyDeoptContinuationDescriptorParameterIndices::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1960_VALUE.p() }),
        );
        let language_mode = self.parameter::<Smi>(
            ProxySetPropertyTrapResultLazyDeoptContinuationDescriptorParameterIndices::LanguageMode,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1545_VALUE.p() }),
        );
        let trap_result = self.parameter::<Object>(
            ProxySetPropertyTrapResultLazyDeoptContinuationDescriptorParameterIndices::TrapResult,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2042_VALUE.p() }),
        );
        rt::object!(
            if_true = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_false = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.branch_if_to_boolean_is_true(trap_result, if_true, if_false);
        self.bind(if_true);
        let name = cast!(
            self,
            self.call_builtin_with_arg::<Object, JSAny>(builtin::ToName, TNode::from_t_node_context(context), key),
            Object,
            Name
        );
        self.check_get_set_trap_result_access_kind(context, target, name, value, AccessKind::Set);
        self.return_(value);
        self.bind(if_false);
        rt::object!(
            if_strict = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            if_sloppy =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.branch_integral_t(
            TNode::from_t_node(self.smi_equal(language_mode, self.smi_constant_language_mode(LanguageMode::Strict))),
            if_strict,
            if_sloppy,
            BranchHint::None,
        );
        self.bind(if_strict);
        let name = cast!(
            self,
            self.call_builtin_with_arg::<Object, JSAny>(builtin::ToName, TNode::from_t_node_context(context), key),
            Object,
            Name
        );
        self.throw_type_error_object(
            context,
            MessageTemplate::ProxyTrapReturnedFalsishFor,
            optional_3::from_value_3::<_, InternalizedString>(
                self.heap_constant_no_hole::<InternalizedString, Handle_2<InternalizedString>>(
                    self.isolate().factory().set_string_2(),
                ),
            ),
            optional_3::from_value_3::<_, Name>(name),
            optional_3::from_nullopt_t(NULLOPT),
        );
        self.bind(if_sloppy);
        self.return_(value);
    }

    #[inline]
    pub unsafe fn destroy(&self) { ProxiesCodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: ProxySetPropertyTrapResultLazyDeoptContinuationDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { ProxiesCodeStubAssembler::construct(self, state); }
}

impl rt::Destroy for ProxySetPropertyTrapResultLazyDeoptContinuationAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ProxySetPropertyTrapResultLazyDeoptContinuationAssembler) {
        ProxySetPropertyTrapResultLazyDeoptContinuationAssembler::destroy(&*this)
    }
}
