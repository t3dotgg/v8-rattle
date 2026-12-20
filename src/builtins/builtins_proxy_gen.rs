// Copyright 2016 the V8 project authors. All rights reserved.
// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-proxy-gen.cc, src/builtins/builtins-proxy-gen.h

use crate::builtin_definitions::builtin;
use crate::experimental::redline::commands::selftest_selection::Call;
use crate::gen_::torque_generated::exported_macros_assembler::TorqueGeneratedExportedMacrosAssembler;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::functional::function_2;
use crate::lib::optional::{NULLOPT, optional};
use crate::lib::source_location::source_location;
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_6, BitFieldBool17, BitFieldBool18, BitFieldU32_6_11};
use crate::src::base::flags::Flags;
use crate::src::builtins::builtins::{Builtins, Generate};
use crate::src::builtins::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_1168_VALUE, SOURCE_LOCATION_IMPL_1352_VALUE, SOURCE_LOCATION_IMPL_1425_VALUE,
    SOURCE_LOCATION_IMPL_1450_VALUE, SOURCE_LOCATION_IMPL_1467_VALUE, SOURCE_LOCATION_IMPL_1529_VALUE,
    SOURCE_LOCATION_IMPL_1589_VALUE, SOURCE_LOCATION_IMPL_1634_VALUE, SOURCE_LOCATION_IMPL_1663_VALUE,
    SOURCE_LOCATION_IMPL_1709_VALUE, SOURCE_LOCATION_IMPL_1714_VALUE, SOURCE_LOCATION_IMPL_1741_VALUE,
    SOURCE_LOCATION_IMPL_1841_VALUE, SOURCE_LOCATION_IMPL_1879_VALUE, SOURCE_LOCATION_IMPL_1912_VALUE,
    SOURCE_LOCATION_IMPL_1923_VALUE, SOURCE_LOCATION_IMPL_1986_VALUE, SOURCE_LOCATION_IMPL_1992_VALUE,
    SOURCE_LOCATION_IMPL_2013_VALUE, SOURCE_LOCATION_IMPL_290_VALUE, SOURCE_LOCATION_IMPL_354_VALUE,
    SOURCE_LOCATION_IMPL_422_VALUE, SOURCE_LOCATION_IMPL_462_VALUE, SOURCE_LOCATION_IMPL_550_VALUE,
    SOURCE_LOCATION_IMPL_625_VALUE, SOURCE_LOCATION_IMPL_755_VALUE, SOURCE_LOCATION_IMPL_875_VALUE,
    SOURCE_LOCATION_IMPL_880_VALUE, SOURCE_LOCATION_IMPL_890_VALUE, SOURCE_LOCATION_IMPL_897_VALUE,
    SOURCE_LOCATION_IMPL_909_VALUE, SOURCE_LOCATION_IMPL_954_VALUE,
};
use crate::src::builtins::copies::src::codegen::tnode::{
    MACHINE_REPRESENTATION_OF_VALUE, PHI_MACHINE_REPRESENTATION_OF_HEAP_OBJECT, PHI_MACHINE_REPRESENTATION_OF_MAP,
};
use crate::src::codegen::code_stub_assembler::{
    AllocationFlag, CodeStubArguments, CodeStubAssembler, ExpectedReceiverMode, GetOwnPropertyMode, SameValueMode,
};
use crate::src::codegen::define_code_stub_assembler_macros::{bind, bind_2};
use crate::src::codegen::interface_descriptors::{
    ArrayIncludesHoleyDoublesDescriptorParameterIndices_9, CallTrampolineDescriptorParameterIndices,
    JSTrampolineDescriptorParameterIndices, ProxyGetPropertyTrapResultLazyDeoptContinuationDescriptorParameterIndices,
    ProxySetPropertyTrapResultLazyDeoptContinuationDescriptorParameterIndices,
};
use crate::src::codegen::tnode::{
    Int32T, IntPtrT, IntegralT, MACHINE_REPRESENTATION_OF_VALUE_2, MachineRepresentationOf,
    PHI_MACHINE_REPRESENTATION_OF, PHI_MACHINE_REPRESENTATION_OF_OBJECT, RawPtrT, TNode, Uint32T, Word32T, WordT,
};
use crate::src::common::globals::{BranchHint, ConvertReceiverMode, GotoHint, LanguageMode, TAGGED_SIZE, int31_t};
use crate::src::common::message_template::MessageTemplate;
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerCheckedNode, CodeAssemblerLabel, CodeAssemblerLabelType, CodeAssemblerState, Parameter,
    TypedCodeAssemblerVariable, cast_2, cast_4,
};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::Handle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::ic::accessor_assembler::AccessorAssembler;
use crate::src::ic::handler_configuration::LoadHandler;
use crate::src::objects::contexts::{Context, ContextField, NativeContext};
use crate::src::objects::data_handler::DataHandler;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::js_proxy::{AccessKind, JSProxy};
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::Object;
use crate::src::objects::property_details::PropertyDetails;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::InternalizedString;
use crate::src::objects::union::{UnionHeapNumberBigInt, UnionHeapObject, UnionObject};
use crate::src::roots::roots::RootIndex;
use crate::src::runtime::runtime::FunctionId;
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProxiesCodeStubAssembler {
    pub base: CodeStubAssembler,
}

impl ProxiesCodeStubAssembler {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

pub type ProxyRevokeFunctionContextSlot = u32;
impl ProxiesCodeStubAssembler {
    pub const PROXY_SLOT: ProxyRevokeFunctionContextSlot = ContextField::MIN_CONTEXT_SLOTS as u32;
    pub const PROXY_CONTEXT_LENGTH: ProxyRevokeFunctionContextSlot = Self::PROXY_SLOT + 1;

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    /// For Torque, which has no type for the enum.
    #[inline]
    pub unsafe fn check_get_set_trap_result(
        this: *mut Self,
        context: TNode<Context>,
        target: TNode<JSReceiver>,
        name: TNode<Name>,
        trap_result: TNode<Object>,
        access_kind: int31_t,
    ) {
        Self::check_get_set_trap_result_access_kind(
            this,
            context,
            target,
            name,
            trap_result,
            AccessKind::access_kind(access_kind.to_i32() as u32),
        );
    }
}

impl rt::Destroy for ProxiesCodeStubAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ProxiesCodeStubAssembler) { ProxiesCodeStubAssembler::destroy(this) }
}

impl ProxiesCodeStubAssembler {
    pub unsafe fn allocate_proxy(
        this: *mut Self,
        context: TNode<Context>,
        target: TNode<JSReceiver>,
        handler: TNode<JSReceiver>,
        flags: TNode<Int32T>,
    ) -> TNode<JSProxy> {
        rt::object!(
            TypedCodeAssemblerVariable<Map>,
            map = TypedCodeAssemblerVariable::<Map>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_MAP as u8 }>(
                &raw mut (*this).base.base_code_assembler
            )
        );
        rt::object!(
            callable_target = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            constructor_target = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            none_target = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            create_proxy = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        let native_context = CodeStubAssembler::load_native_context(this as *mut CodeStubAssembler, context);
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_callable(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::from_t_node_js_receiver(target),
            )),
            callable_target,
            none_target,
            BranchHint::None,
        );
        bind!(this, callable_target);
        // Every object that is a constructor is implicitly callable
        // so it's okay to nest this check here
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_constructor(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::from_t_node_js_receiver(target),
            )),
            constructor_target,
            GotoHint::None,
        );
        TypedCodeAssemblerVariable::<Map>::assign(
            map,
            <CodeAssemblerCheckedNode<Object, true>>::to_map_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base_code_assembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_3(
                    &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                    TNode::<Context>::from_t_node_native_context(native_context),
                    ContextField::PROXY_CALLABLE_MAP_INDEX as i32,
                ),
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, create_proxy);
        bind!(this, constructor_target);
        TypedCodeAssemblerVariable::<Map>::assign(
            map,
            <CodeAssemblerCheckedNode<Object, true>>::to_map_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base_code_assembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_3(
                    &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                    TNode::<Context>::from_t_node_native_context(native_context),
                    ContextField::PROXY_CONSTRUCTOR_MAP_INDEX as i32,
                ),
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, create_proxy);
        bind!(this, none_target);
        TypedCodeAssemblerVariable::<Map>::assign(
            map,
            <CodeAssemblerCheckedNode<Object, true>>::to_map_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base_code_assembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_3(
                    &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                    TNode::<Context>::from_t_node_native_context(native_context),
                    ContextField::PROXY_MAP_INDEX as i32,
                ),
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, create_proxy);
        bind!(this, create_proxy);
        let proxy = CodeStubAssembler::allocate_i32(
            this as *mut CodeStubAssembler,
            JSProxy::SIZE,
            <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
        );
        CodeStubAssembler::store_map_no_write_barrier_map(
            this as *mut CodeStubAssembler,
            proxy,
            TypedCodeAssemblerVariable::<Map>::value(map),
        );
        let empty_dict = RootIndex::EmptyPropertyDictionary;
        CodeStubAssembler::store_object_field_root(
            this as *mut CodeStubAssembler,
            proxy,
            offset_of!(JSProxy, base.properties_or_hash) as i32,
            empty_dict,
        );
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<
            JSReceiver,
            { MACHINE_REPRESENTATION_OF_VALUE_2 as u8 },
        >(this as *mut CodeStubAssembler, proxy, offset_of!(JSProxy, target) as i32, target);
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<
            JSReceiver,
            { MACHINE_REPRESENTATION_OF_VALUE_2 as u8 },
        >(this as *mut CodeStubAssembler, proxy, offset_of!(JSProxy, handler) as i32, handler);
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<Int32T, { MACHINE_REPRESENTATION_OF_VALUE as u8 }>(
            this as *mut CodeStubAssembler,
            proxy,
            offset_of!(JSProxy, flags) as i32,
            flags,
        );
        <CodeAssemblerCheckedNode<HeapObject, true>>::to_js_proxy_t_node(&mut CodeAssembler::cast_t_node::<HeapObject>(
            &raw mut (*this).base.base_code_assembler,
            proxy,
            rt::EMPTY.as_ptr(),
        ))
    }

    pub unsafe fn create_proxy_revoke_function_context(
        this: *mut Self,
        proxy: TNode<JSProxy>,
        native_context: TNode<NativeContext>,
    ) -> TNode<Context> {
        let context = TorqueGeneratedExportedMacrosAssembler::AllocateSyntheticFunctionContext(
            &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
            native_context,
            int31_t::new(Self::PROXY_CONTEXT_LENGTH as i32),
        );
        CodeStubAssembler::store_context_element_no_write_barrier(
            this as *mut CodeStubAssembler,
            context,
            Self::PROXY_SLOT as i32,
            TNode::<Object>::from_t_node_js_proxy(proxy),
        );
        context
    }

    pub unsafe fn allocate_proxy_revoke_function(
        this: *mut Self,
        context: TNode<Context>,
        proxy: TNode<JSProxy>,
    ) -> TNode<JSFunction> {
        let native_context = CodeStubAssembler::load_native_context(this as *mut CodeStubAssembler, context);
        let proxy_context = Self::create_proxy_revoke_function_context(this, proxy, native_context);
        CodeStubAssembler::allocate_root_function_with_context_root_index(
            this as *mut CodeStubAssembler,
            RootIndex::ProxyRevokeSharedFun,
            proxy_context,
            optional::<TNode<NativeContext>>::from_v_2(native_context),
        )
    }
}

impl Generate {
    pub unsafe fn CallProxy(state: *mut CodeAssemblerState) {
        rt::object!(assembler = CallProxyAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"CallProxy".as_ptr(),
            c"../../src/builtins/builtins-proxy-gen.cc".as_ptr(),
            95,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::CallProxy);
        CallProxyAssembler::generate_call_proxy_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallProxyAssembler {
    pub base: ProxiesCodeStubAssembler,
}

impl CallProxyAssembler {
    pub unsafe fn generate_call_proxy_impl(this: *mut Self) {
        let argc = Self::unchecked_parameter(this, CallTrampolineDescriptorParameterIndices::ActualArgumentsCount);
        let argc_ptr = CodeAssembler::change_int32_to_int_ptr(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Word32T>::from_t_node_int32_t(argc),
        );
        let proxy = Self::parameter::<JSProxy>(
            this,
            CallTrampolineDescriptorParameterIndices::Function,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1168_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            CallTrampolineDescriptorParameterIndices::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2013_VALUE.p() }),
        );
        CodeStubAssembler::perform_stack_check(&raw mut (*this).base.base, context);
        rt::object!(
            throw_proxy_handler_revoked = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        rt::object!(
            trap_undefined = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        // 1. Let handler be the value of the [[ProxyHandler]] internal slot of O.
        let handler =
            <CodeAssemblerCheckedNode<Object, true>>::to_null_union_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base.base_code_assembler,
                CodeStubAssembler::load_object_field(
                    &raw mut (*this).base.base,
                    TNode::<HeapObject>::from_t_node_js_proxy(proxy),
                    offset_of!(JSProxy, handler) as i32,
                ),
                rt::EMPTY.as_ptr(),
            ));
        // 2. If handler is null, throw a TypeError exception.
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_null(
                &raw mut (*this).base.base,
                TNode::<Object>::from_t_node_null_union_null(handler),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1529_VALUE.p() }),
            )),
            throw_proxy_handler_revoked,
            GotoHint::None,
        );
        // 3. Assert: Type(handler) is Object.
        // 4. Let target be the value of the [[ProxyTarget]] internal slot of O.
        let target = CodeStubAssembler::load_object_field(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::from_t_node_js_proxy(proxy),
            offset_of!(JSProxy, target) as i32,
        );
        // 5. Let trap be ? GetMethod(handler, "apply").
        // 6. If trap is undefined, then
        let trap_name =
            Handle::<Name>::from_handle::<InternalizedString>(FactoryBase::<Factory>::apply_string::<Isolate>(
                CodeAssembler::factory(&raw const (*this).base.base.base_code_assembler) as *mut FactoryBase<Factory>,
            ));
        let trap = TNode::<Object>::from_t_node_js_any(CodeStubAssembler::get_method(
            &raw mut (*this).base.base,
            context,
            TNode::<UnionHeapNumberBigInt>::from_t_node_null_union_null(handler),
            trap_name,
            trap_undefined,
        ));
        rt::local!(args = CodeStubArguments::construct(&raw mut (*this).base.base, argc_ptr));
        let receiver = CodeStubArguments::get_receiver(args);
        // 7. Let argArray be CreateArrayFromList(argumentsList).
        let array = TorqueGeneratedExportedMacrosAssembler::EmitFastNewAllArguments(
            &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
            CodeAssembler::unchecked_cast_t_node::<Context, Context>(
                &raw mut (*this).base.base.base_code_assembler,
                context,
            ),
            CodeAssembler::unchecked_cast_t_node::<RawPtrT, RawPtrT>(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssembler::load_frame_pointer(&raw mut (*this).base.base.base_code_assembler),
            ),
            CodeAssembler::unchecked_cast_t_node::<IntPtrT, IntPtrT>(
                &raw mut (*this).base.base.base_code_assembler,
                CodeStubArguments::get_length_without_receiver(args),
            ),
        );
        // 8. Return Call(trap, handler, «target, thisArgument, argArray»).
        let result = TNode::<Object>::from_t_node_js_any(CodeStubAssembler::call_js_any_context::<
            Object,
            Object,
            UnionHeapNumberBigInt,
            JSArray,
        >(
            &raw mut (*this).base.base,
            context,
            trap,
            TNode::<UnionHeapNumberBigInt>::from_t_node_null_union_null(handler),
            target,
            receiver,
            array,
        ));
        CodeStubArguments::pop_and_return(
            args,
            <CodeAssemblerCheckedNode<Object, true>>::to_js_any_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base.base_code_assembler,
                result,
                rt::EMPTY.as_ptr(),
            )),
        );
        bind_2!(this, trap_undefined);
        // 6.a. Return Call(target, thisArgument, argumentsList).
        CodeAssembler::tail_call_builtin_builtin::<Object, Int32T>(
            &raw mut (*this).base.base.base_code_assembler,
            Builtins::Call(ConvertReceiverMode::Any),
            TNode::<Object>::from_t_node_context(context),
            target,
            argc,
        );
        bind_2!(this, throw_proxy_handler_revoked);
        CodeStubAssembler::throw_type_error(
            &raw mut (*this).base.base,
            context,
            MessageTemplate::ProxyRevoked,
            c"apply".as_ptr(),
            std::ptr::null::<i8>(),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ProxiesCodeStubAssembler::destroy(this as *mut ProxiesCodeStubAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        ProxiesCodeStubAssembler::construct(this as *mut ProxiesCodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: CallTrampolineDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: CallTrampolineDescriptorParameterIndices,
    ) -> TNode<Int32T> {
        CodeAssembler::unchecked_parameter::<Int32T>(&raw mut (*this).base.base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for CallProxyAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallProxyAssembler) { CallProxyAssembler::destroy(this) }
}

impl Generate {
    pub unsafe fn ConstructProxy(state: *mut CodeAssemblerState) {
        rt::object!(assembler = ConstructProxyAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ConstructProxy".as_ptr(),
            c"../../src/builtins/builtins-proxy-gen.cc".as_ptr(),
            149,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::ConstructProxy);
        ConstructProxyAssembler::generate_construct_proxy_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstructProxyAssembler {
    pub base: ProxiesCodeStubAssembler,
}

impl ConstructProxyAssembler {
    pub unsafe fn generate_construct_proxy_impl(this: *mut Self) {
        let argc = Self::unchecked_parameter(this, JSTrampolineDescriptorParameterIndices::ActualArgumentsCount);
        let argc_ptr = CodeAssembler::change_int32_to_int_ptr(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Word32T>::from_t_node_int32_t(argc),
        );
        let proxy = Self::parameter::<JSProxy>(
            this,
            JSTrampolineDescriptorParameterIndices::Target,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1912_VALUE.p() }),
        );
        let new_target = Self::parameter::<Object>(
            this,
            JSTrampolineDescriptorParameterIndices::NewTarget,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1450_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            JSTrampolineDescriptorParameterIndices::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1589_VALUE.p() }),
        );
        CodeStubAssembler::perform_stack_check(&raw mut (*this).base.base, context);
        rt::object!(
            throw_proxy_handler_revoked = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        rt::object!(
            trap_undefined = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            not_an_object = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        // 1. Let handler be the value of the [[ProxyHandler]] internal slot of O.
        let handler =
            <CodeAssemblerCheckedNode<Object, true>>::to_null_union_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base.base_code_assembler,
                CodeStubAssembler::load_object_field(
                    &raw mut (*this).base.base,
                    TNode::<HeapObject>::from_t_node_js_proxy(proxy),
                    offset_of!(JSProxy, handler) as i32,
                ),
                rt::EMPTY.as_ptr(),
            ));
        // 2. If handler is null, throw a TypeError exception.
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_null(
                &raw mut (*this).base.base,
                TNode::<Object>::from_t_node_null_union_null(handler),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1923_VALUE.p() }),
            )),
            throw_proxy_handler_revoked,
            GotoHint::None,
        );
        // 3. Assert: Type(handler) is Object.
        // 4. Let target be the value of the [[ProxyTarget]] internal slot of O.
        let target = CodeStubAssembler::load_object_field(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::from_t_node_js_proxy(proxy),
            offset_of!(JSProxy, target) as i32,
        );
        // 5. Let trap be ? GetMethod(handler, "construct").
        // 6. If trap is undefined, then
        let trap_name =
            Handle::<Name>::from_handle::<InternalizedString>(FactoryBase::<Factory>::construct_string::<Isolate>(
                CodeAssembler::factory(&raw const (*this).base.base.base_code_assembler) as *mut FactoryBase<Factory>,
            ));
        let trap = TNode::<Object>::from_t_node_js_any(CodeStubAssembler::get_method(
            &raw mut (*this).base.base,
            context,
            TNode::<UnionHeapNumberBigInt>::from_t_node_null_union_null(handler),
            trap_name,
            trap_undefined,
        ));
        rt::local!(args = CodeStubArguments::construct(&raw mut (*this).base.base, argc_ptr));
        // 7. Let argArray be CreateArrayFromList(argumentsList).
        let array = TorqueGeneratedExportedMacrosAssembler::EmitFastNewAllArguments(
            &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
            CodeAssembler::unchecked_cast_t_node::<Context, Context>(
                &raw mut (*this).base.base.base_code_assembler,
                context,
            ),
            CodeAssembler::unchecked_cast_t_node::<RawPtrT, RawPtrT>(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssembler::load_frame_pointer(&raw mut (*this).base.base.base_code_assembler),
            ),
            CodeAssembler::unchecked_cast_t_node::<IntPtrT, IntPtrT>(
                &raw mut (*this).base.base.base_code_assembler,
                CodeStubArguments::get_length_without_receiver(args),
            ),
        );
        // 8. Let newObj be ? Call(trap, handler, « target, argArray, newTarget »).
        let new_obj = CodeStubAssembler::call_js_any_context::<Object, Object, JSArray, Object>(
            &raw mut (*this).base.base,
            context,
            trap,
            TNode::<UnionHeapNumberBigInt>::from_t_node_null_union_null(handler),
            target,
            array,
            new_target,
        );
        // 9. If Type(newObj) is not Object, throw a TypeError exception.
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                &raw mut (*this).base.base,
                TNode::<UnionHeapObject>::from_t_node_js_any(new_obj),
            )),
            not_an_object,
            GotoHint::None,
        );
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::js_any_is_not_primitive(
                &raw mut (*this).base.base,
                <CodeAssemblerCheckedNode<UnionHeapNumberBigInt, true>>::to_heap_object_t_node(
                    &mut CodeAssembler::cast_t_node::<UnionHeapNumberBigInt>(
                        &raw mut (*this).base.base.base_code_assembler,
                        new_obj,
                        rt::EMPTY.as_ptr(),
                    ),
                ),
            )),
            not_an_object,
            GotoHint::None,
        );
        // 10. Return newObj.
        CodeStubArguments::pop_and_return(args, new_obj);
        bind_2!(this, not_an_object);
        CodeStubAssembler::throw_type_error_object(
            &raw mut (*this).base.base,
            context,
            MessageTemplate::ProxyConstructNonObject,
            optional::<TNode<Object>>::from_v_6::<TNode<UnionHeapNumberBigInt>, UnionHeapNumberBigInt>(new_obj),
            optional::<TNode<Object>>::from_nullopt_t(NULLOPT),
            optional::<TNode<Object>>::from_nullopt_t(NULLOPT),
        );
        bind_2!(this, trap_undefined);
        // 6.a. Assert: target has a [[Construct]] internal method.
        // 6.b. Return ? Construct(target, argumentsList, newTarget).
        CodeAssembler::tail_call_builtin_t_node_t_node::<Object, Object, Int32T>(
            &raw mut (*this).base.base.base_code_assembler,
            builtin::Construct,
            TNode::<Object>::from_t_node_context(context),
            target,
            new_target,
            argc,
        );
        bind_2!(this, throw_proxy_handler_revoked);
        CodeStubAssembler::throw_type_error(
            &raw mut (*this).base.base,
            context,
            MessageTemplate::ProxyRevoked,
            c"construct".as_ptr(),
            std::ptr::null::<i8>(),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ProxiesCodeStubAssembler::destroy(this as *mut ProxiesCodeStubAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        ProxiesCodeStubAssembler::construct(this as *mut ProxiesCodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: JSTrampolineDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(this: *mut Self, index: JSTrampolineDescriptorParameterIndices) -> TNode<Int32T> {
        CodeAssembler::unchecked_parameter::<Int32T>(&raw mut (*this).base.base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for ConstructProxyAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ConstructProxyAssembler) { ConstructProxyAssembler::destroy(this) }
}

impl ProxiesCodeStubAssembler {
    pub unsafe fn check_get_set_trap_result_access_kind(
        this: *mut Self,
        context: TNode<Context>,
        target: TNode<JSReceiver>,
        name: TNode<Name>,
        trap_result: TNode<Object>,
        access_kind: AccessKind,
    ) {
        // TODO(mslekova): Think of a better name for the trap_result param.
        let map = CodeStubAssembler::load_map(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_js_receiver(target),
        );
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_value = TypedCodeAssemblerVariable::<Object>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 }>(
                &raw mut (*this).base.base_code_assembler
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<Uint32T>,
            var_details = TypedCodeAssemblerVariable::<Uint32T>::construct::<{ PHI_MACHINE_REPRESENTATION_OF as u8 }>(
                &raw mut (*this).base.base_code_assembler
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_raw_value = TypedCodeAssemblerVariable::<Object>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        rt::object!(
            if_found_value = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            check_in_runtime = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        rt::object!(
            check_passed = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_unique_name_no_index(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::from_t_node_name(name),
            )),
            check_in_runtime,
            GotoHint::None,
        );
        let instance_type = CodeStubAssembler::load_instance_type(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_js_receiver(target),
        );
        CodeStubAssembler::try_get_own_property_uint32_t(
            this as *mut CodeStubAssembler,
            context,
            TNode::<UnionHeapNumberBigInt>::from_t_node_js_receiver(target),
            target,
            map,
            TNode::<Int32T>::from_t_node_uint16_t(instance_type),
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
        bind!(this, if_found_value);
        {
            rt::object!(
                throw_non_configurable_data = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::Deferred
                )
            );
            rt::object!(
                throw_non_configurable_accessor = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::Deferred
                )
            );
            rt::object!(
                check_accessor = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                check_data = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            // If targetDesc is not undefined and targetDesc.[[Configurable]] is
            // false, then:
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_set_word32_with_mask(
                    this as *mut CodeStubAssembler,
                    TNode::<Word32T>::from_t_node_uint32_t(TypedCodeAssemblerVariable::<Uint32T>::value(var_details)),
                    PropertyDetails::ATTRIBUTES_DONT_DELETE_MASK as u32,
                )),
                check_passed,
                GotoHint::None,
            );
            // If is_data_descriptor(targetDesc) is true and
            // targetDesc.[[Writable]] is false, then:
            CodeStubAssembler::branch_if_accessor_pair(
                this as *mut CodeStubAssembler,
                TypedCodeAssemblerVariable::<Object>::value(var_raw_value),
                check_accessor,
                check_data,
            );
            bind!(this, check_data);
            let read_only = CodeStubAssembler::is_set_word32_with_mask(
                this as *mut CodeStubAssembler,
                TNode::<Word32T>::from_t_node_uint32_t(TypedCodeAssemblerVariable::<Uint32T>::value(var_details)),
                PropertyDetails::ATTRIBUTES_READ_ONLY_MASK as u32,
            );
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(read_only),
                check_passed,
                GotoHint::None,
            );
            // If SameValue(trapResult, targetDesc.[[Value]]) is false,
            // throw a type_error exception.
            CodeStubAssembler::branch_if_same_value(
                this as *mut CodeStubAssembler,
                trap_result,
                TypedCodeAssemblerVariable::<Object>::value(var_value),
                check_passed,
                throw_non_configurable_data,
                SameValueMode::Full,
            );
            bind!(this, check_accessor);
            let accessor_pair = cast_2!(this, TypedCodeAssemblerVariable::<Object>::value(var_raw_value));
            if matches!(access_kind, AccessKind::Get) {
                rt::object!(
                    continue_check = CodeAssemblerLabel::construct(
                        &raw mut (*this).base.base_code_assembler,
                        CodeAssemblerLabelType::Deferred
                    )
                );
                // 10.b. If is_accessor_descriptor(targetDesc) is true and
                // targetDesc.[[Get]] is undefined, then:
                let getter = CodeStubAssembler::load_accessor_pair_getter(
                    this as *mut CodeStubAssembler,
                    <CodeAssemblerCheckedNode<HeapObject, true>>::to_accessor_pair_t_node(
                        &mut CodeAssembler::cast_t_node::<HeapObject>(
                            &raw mut (*this).base.base_code_assembler,
                            accessor_pair,
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                );
                // Here we check for null as well because if the getter was never
                // defined it's set as null.
                CodeAssembler::goto_if(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_undefined(
                        this as *mut CodeStubAssembler,
                        getter,
                        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1879_VALUE.p() }),
                    )),
                    continue_check,
                    GotoHint::None,
                );
                CodeAssembler::goto_if(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_null(
                        this as *mut CodeStubAssembler,
                        getter,
                        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1425_VALUE.p() }),
                    )),
                    continue_check,
                    GotoHint::None,
                );
                CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, check_passed);
                // 10.b.i. If trapResult is not undefined, throw a type_error exception.
                bind!(this, continue_check);
                CodeAssembler::goto_if_not(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_undefined(
                        this as *mut CodeStubAssembler,
                        trap_result,
                        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_755_VALUE.p() }),
                    )),
                    throw_non_configurable_accessor,
                    GotoHint::None,
                );
            } else {
                // 11.b.i. If targetDesc.[[Set]] is undefined, throw a type_error
                // exception.
                let setter = CodeStubAssembler::load_accessor_pair_setter(
                    this as *mut CodeStubAssembler,
                    <CodeAssemblerCheckedNode<HeapObject, true>>::to_accessor_pair_t_node(
                        &mut CodeAssembler::cast_t_node::<HeapObject>(
                            &raw mut (*this).base.base_code_assembler,
                            accessor_pair,
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                );
                CodeAssembler::goto_if(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_undefined(
                        this as *mut CodeStubAssembler,
                        setter,
                        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_625_VALUE.p() }),
                    )),
                    throw_non_configurable_accessor,
                    GotoHint::None,
                );
                CodeAssembler::goto_if(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_null(
                        this as *mut CodeStubAssembler,
                        setter,
                        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_290_VALUE.p() }),
                    )),
                    throw_non_configurable_accessor,
                    GotoHint::None,
                );
            }
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, check_passed);
            bind!(this, throw_non_configurable_data);
            if matches!(access_kind, AccessKind::Get) {
                CodeStubAssembler::throw_type_error_object(
                    this as *mut CodeStubAssembler,
                    context,
                    MessageTemplate::ProxyGetNonConfigurableData,
                    optional::<TNode<Object>>::from_v_6::<TNode<Name>, Name>(name),
                    optional::<TNode<Object>>::from_v(TypedCodeAssemblerVariable::<Object>::value(var_value)),
                    optional::<TNode<Object>>::from_v_ref(trap_result),
                );
            } else {
                CodeStubAssembler::throw_type_error_object(
                    this as *mut CodeStubAssembler,
                    context,
                    MessageTemplate::ProxySetFrozenData,
                    optional::<TNode<Object>>::from_v_6::<TNode<Name>, Name>(name),
                    optional::<TNode<Object>>::from_nullopt_t(NULLOPT),
                    optional::<TNode<Object>>::from_nullopt_t(NULLOPT),
                );
            }
            bind!(this, throw_non_configurable_accessor);
            if matches!(access_kind, AccessKind::Get) {
                CodeStubAssembler::throw_type_error_object(
                    this as *mut CodeStubAssembler,
                    context,
                    MessageTemplate::ProxyGetNonConfigurableAccessor,
                    optional::<TNode<Object>>::from_v_6::<TNode<Name>, Name>(name),
                    optional::<TNode<Object>>::from_v_ref(trap_result),
                    optional::<TNode<Object>>::from_nullopt_t(NULLOPT),
                );
            } else {
                CodeStubAssembler::throw_type_error_object(
                    this as *mut CodeStubAssembler,
                    context,
                    MessageTemplate::ProxySetFrozenAccessor,
                    optional::<TNode<Object>>::from_v_6::<TNode<Name>, Name>(name),
                    optional::<TNode<Object>>::from_nullopt_t(NULLOPT),
                    optional::<TNode<Object>>::from_nullopt_t(NULLOPT),
                );
            }
            bind!(this, check_in_runtime);
            CodeAssembler::call_runtime_object_function_id_t_node::<Name, JSReceiver, Smi>(
                &raw mut (*this).base.base_code_assembler,
                FunctionId::CheckProxyGetSetTrapResult,
                TNode::<Object>::from_t_node_context(context),
                name,
                target,
                trap_result,
                CodeAssembler::smi_constant_access_kind(&raw mut (*this).base.base_code_assembler, access_kind),
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, check_passed);
            bind!(this, check_passed);
        }
    }

    pub unsafe fn check_has_trap_result(
        this: *mut Self,
        context: TNode<Context>,
        target: TNode<JSReceiver>,
        name: TNode<Name>,
    ) {
        let target_map = CodeStubAssembler::load_map(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_js_receiver(target),
        );
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_value = TypedCodeAssemblerVariable::<Object>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 }>(
                &raw mut (*this).base.base_code_assembler
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<Uint32T>,
            var_details = TypedCodeAssemblerVariable::<Uint32T>::construct::<{ PHI_MACHINE_REPRESENTATION_OF as u8 }>(
                &raw mut (*this).base.base_code_assembler
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_raw_value = TypedCodeAssemblerVariable::<Object>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        rt::object!(
            if_found_value = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        rt::object!(
            throw_non_configurable = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        rt::object!(
            throw_non_extensible = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        rt::object!(
            check_passed = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            check_in_runtime = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        // 9.a. Let targetDesc be ? target.[[GetOwnProperty]](P).
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_unique_name_no_index(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::from_t_node_name(name),
            )),
            check_in_runtime,
            GotoHint::None,
        );
        let instance_type = CodeStubAssembler::load_instance_type(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_js_receiver(target),
        );
        CodeStubAssembler::try_get_own_property_uint32_t(
            this as *mut CodeStubAssembler,
            context,
            TNode::<UnionHeapNumberBigInt>::from_t_node_js_receiver(target),
            target,
            target_map,
            TNode::<Int32T>::from_t_node_uint16_t(instance_type),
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
        bind!(this, if_found_value);
        // 9.b.i. If targetDesc.[[Configurable]] is false, throw a type_error
        // exception.
        let non_configurable = CodeStubAssembler::is_set_word32_with_mask(
            this as *mut CodeStubAssembler,
            TNode::<Word32T>::from_t_node_uint32_t(TypedCodeAssemblerVariable::<Uint32T>::value(var_details)),
            PropertyDetails::ATTRIBUTES_DONT_DELETE_MASK as u32,
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(non_configurable),
            throw_non_configurable,
            GotoHint::None,
        );
        // 9.b.ii. Let extensibleTarget be ? IsExtensible(target).
        let target_extensible = CodeStubAssembler::is_extensible_map(this as *mut CodeStubAssembler, target_map);
        // 9.b.iii. If extensibleTarget is false, throw a type_error exception.
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(target_extensible),
            throw_non_extensible,
            GotoHint::None,
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, check_passed);
        bind!(this, throw_non_configurable);
        CodeStubAssembler::throw_type_error_object(
            this as *mut CodeStubAssembler,
            context,
            MessageTemplate::ProxyHasNonConfigurable,
            optional::<TNode<Object>>::from_v_6::<TNode<Name>, Name>(name),
            optional::<TNode<Object>>::from_nullopt_t(NULLOPT),
            optional::<TNode<Object>>::from_nullopt_t(NULLOPT),
        );
        bind!(this, throw_non_extensible);
        CodeStubAssembler::throw_type_error_object(
            this as *mut CodeStubAssembler,
            context,
            MessageTemplate::ProxyHasNonExtensible,
            optional::<TNode<Object>>::from_v_6::<TNode<Name>, Name>(name),
            optional::<TNode<Object>>::from_nullopt_t(NULLOPT),
            optional::<TNode<Object>>::from_nullopt_t(NULLOPT),
        );
        bind!(this, check_in_runtime);
        CodeAssembler::call_runtime_function_id::<Name, JSReceiver, Object>(
            &raw mut (*this).base.base_code_assembler,
            FunctionId::CheckProxyHasTrapResult,
            TNode::<Object>::from_t_node_context(context),
            name,
            target,
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, check_passed);
        bind!(this, check_passed);
    }

    pub unsafe fn check_delete_trap_result(
        this: *mut Self,
        context: TNode<Context>,
        target: TNode<JSReceiver>,
        name: TNode<Name>,
    ) {
        let target_map = CodeStubAssembler::load_map(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_js_receiver(target),
        );
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_value = TypedCodeAssemblerVariable::<Object>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 }>(
                &raw mut (*this).base.base_code_assembler
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<Uint32T>,
            var_details = TypedCodeAssemblerVariable::<Uint32T>::construct::<{ PHI_MACHINE_REPRESENTATION_OF as u8 }>(
                &raw mut (*this).base.base_code_assembler
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_raw_value = TypedCodeAssemblerVariable::<Object>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        rt::object!(
            if_found_value = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        rt::object!(
            throw_non_configurable = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        rt::object!(
            throw_non_extensible = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        rt::object!(
            check_passed = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            check_in_runtime = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        // 10. Let targetDesc be ? target.[[GetOwnProperty]](P).
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_unique_name_no_index(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::from_t_node_name(name),
            )),
            check_in_runtime,
            GotoHint::None,
        );
        let instance_type = CodeStubAssembler::load_instance_type(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_js_receiver(target),
        );
        CodeStubAssembler::try_get_own_property_uint32_t(
            this as *mut CodeStubAssembler,
            context,
            TNode::<UnionHeapNumberBigInt>::from_t_node_js_receiver(target),
            target,
            target_map,
            TNode::<Int32T>::from_t_node_uint16_t(instance_type),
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
        bind!(this, if_found_value);
        // 12. If targetDesc.[[Configurable]] is false, throw a TypeError exception.
        let non_configurable = CodeStubAssembler::is_set_word32_with_mask(
            this as *mut CodeStubAssembler,
            TNode::<Word32T>::from_t_node_uint32_t(TypedCodeAssemblerVariable::<Uint32T>::value(var_details)),
            PropertyDetails::ATTRIBUTES_DONT_DELETE_MASK as u32,
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(non_configurable),
            throw_non_configurable,
            GotoHint::None,
        );
        // 13. Let extensibleTarget be ? IsExtensible(target).
        let target_extensible = CodeStubAssembler::is_extensible_map(this as *mut CodeStubAssembler, target_map);
        // 14. If extensibleTarget is false, throw a TypeError exception.
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(target_extensible),
            throw_non_extensible,
            GotoHint::None,
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, check_passed);
        bind!(this, throw_non_configurable);
        CodeStubAssembler::throw_type_error_object(
            this as *mut CodeStubAssembler,
            context,
            MessageTemplate::ProxyDeletePropertyNonConfigurable,
            optional::<TNode<Object>>::from_v_6::<TNode<Name>, Name>(name),
            optional::<TNode<Object>>::from_nullopt_t(NULLOPT),
            optional::<TNode<Object>>::from_nullopt_t(NULLOPT),
        );
        bind!(this, throw_non_extensible);
        CodeStubAssembler::throw_type_error_object(
            this as *mut CodeStubAssembler,
            context,
            MessageTemplate::ProxyDeletePropertyNonExtensible,
            optional::<TNode<Object>>::from_v_6::<TNode<Name>, Name>(name),
            optional::<TNode<Object>>::from_nullopt_t(NULLOPT),
            optional::<TNode<Object>>::from_nullopt_t(NULLOPT),
        );
        bind!(this, check_in_runtime);
        CodeAssembler::call_runtime_function_id::<Name, JSReceiver, Object>(
            &raw mut (*this).base.base_code_assembler,
            FunctionId::CheckProxyDeleteTrapResult,
            TNode::<Object>::from_t_node_context(context),
            name,
            target,
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, check_passed);
        bind!(this, check_passed);
    }
}

impl Generate {
    pub unsafe fn ProxyGetPropertyFastPath(state: *mut CodeAssemblerState) {
        rt::object!(assembler = ProxyGetPropertyFastPathAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ProxyGetPropertyFastPath".as_ptr(),
            c"../../src/builtins/builtins-proxy-gen.cc".as_ptr(),
            433,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::ProxyGetPropertyFastPath);
        ProxyGetPropertyFastPathAssembler::generate_proxy_get_property_fast_path_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProxyGetPropertyFastPathAssembler {
    pub base: ProxiesCodeStubAssembler,
}

impl ProxyGetPropertyFastPathAssembler {
    pub unsafe fn generate_proxy_get_property_fast_path_impl(this: *mut Self) {
        let proxy = Self::parameter::<JSProxy>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_9::Proxy,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1663_VALUE.p() }),
        );
        let name = Self::parameter::<Name>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_9::Name,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_354_VALUE.p() }),
        );
        let receiver = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_9::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1841_VALUE.p() }),
        );
        let handler = Self::parameter::<DataHandler>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_9::Handler,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_890_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_9::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_909_VALUE.p() }),
        );
        rt::object!(
            accessors =
                AccessorAssembler::construct(CodeAssembler::state(&raw mut (*this).base.base.base_code_assembler))
        );
        rt::object!(
            miss = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        // Map checks on target. If the target changes shape the property might have
        // become non-configurable which needs more checking.
        // TODO(olivf): Support a relaxed mode where we can do the required checks
        // from LoadIC::compute_handler dynamically here instead.
        let target = cast_4!(
            this,
            CodeStubAssembler::load_object_field(
                &raw mut (*this).base.base,
                TNode::<HeapObject>::from_t_node_js_proxy(proxy),
                offset_of!(JSProxy, target) as i32
            )
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                &raw mut (*this).base.base,
                TNode::<UnionObject>::from_t_node_heap_object(target),
                TNode::<UnionObject>::from_t_node_null_read_only(CodeStubAssembler::null_constant(
                    &raw mut (*this).base.base,
                )),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1986_VALUE.p() }),
            )),
            miss,
            GotoHint::None,
        );
        let maybe_target_check_map =
            AccessorAssembler::load_handler_data_field(accessors, handler, LoadHandler::PROXY_TARGET_MAP_DATA_INDEX);
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_cleared(
                &raw mut (*this).base.base,
                maybe_target_check_map,
            )),
            miss,
            GotoHint::None,
        );
        let target_check_map =
            <CodeAssemblerCheckedNode<HeapObject, true>>::to_map_t_node(&mut CodeAssembler::cast_t_node::<HeapObject>(
                &raw mut (*this).base.base.base_code_assembler,
                CodeStubAssembler::get_heap_object_assume_weak(&raw mut (*this).base.base, maybe_target_check_map),
                rt::EMPTY.as_ptr(),
            ));
        let target_map = CodeStubAssembler::load_map(&raw mut (*this).base.base, target);
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                &raw mut (*this).base.base,
                TNode::<UnionObject>::from_t_node_map(target_check_map),
                TNode::<UnionObject>::from_t_node_map(target_map),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1992_VALUE.p() }),
            )),
            miss,
            GotoHint::None,
        );
        // LoadIC
        let mut proxy_handler_obj = cast_4!(
            this,
            CodeStubAssembler::load_object_field(
                &raw mut (*this).base.base,
                TNode::<HeapObject>::from_t_node_js_proxy(proxy),
                offset_of!(JSProxy, handler) as i32
            )
        );
        let maybe_load_ic_map = CodeStubAssembler::load_maybe_weak_object_field(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::from_t_node_data_handler(handler),
            DataHandler::offset_of(LoadHandler::PROXY_HANDLER_MAP_DATA_INDEX - 1),
        );
        let load_ic_handler = TNode::<Word32T>::from_t_node_int32_t(CodeStubAssembler::smi_to_int32(
            &raw mut (*this).base.base,
            <CodeAssemblerCheckedNode<UnionHeapObject, true>>::to_smi_t_node(&mut CodeAssembler::cast_t_node::<
                UnionHeapObject,
            >(
                &raw mut (*this).base.base.base_code_assembler,
                CodeStubAssembler::load_maybe_weak_object_field(
                    &raw mut (*this).base.base,
                    TNode::<HeapObject>::from_t_node_data_handler(handler),
                    DataHandler::offset_of(LoadHandler::PROXY_GET_SMI_HANDLER_DATA_INDEX - 1),
                ),
                rt::EMPTY.as_ptr(),
            )),
        ));
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_cleared(
                &raw mut (*this).base.base,
                maybe_load_ic_map,
            )),
            miss,
            GotoHint::None,
        );
        let load_ic_map =
            <CodeAssemblerCheckedNode<HeapObject, true>>::to_map_t_node(&mut CodeAssembler::cast_t_node::<HeapObject>(
                &raw mut (*this).base.base.base_code_assembler,
                CodeStubAssembler::get_heap_object_assume_weak(&raw mut (*this).base.base, maybe_load_ic_map),
                rt::EMPTY.as_ptr(),
            ));
        let handler_map = CodeStubAssembler::load_map(&raw mut (*this).base.base, proxy_handler_obj);
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                &raw mut (*this).base.base,
                TNode::<UnionObject>::from_t_node_map(load_ic_map),
                TNode::<UnionObject>::from_t_node_map(handler_map),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_422_VALUE.p() }),
            )),
            miss,
            GotoHint::None,
        );
        // Inline handle_load_field
        let offset_in_words = CodeAssembler::signed_word_t(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<WordT>::from_t_node_uint_ptr_t(CodeStubAssembler::decode_word_from_word32::<
                u32,
                6,
                11,
                u32,
                { BIT_FIELD_SHIFT_6 },
                { BitFieldU32_6_11::MASK_U32 },
            >(&raw mut (*this).base.base, load_ic_handler)),
        );
        let offset = CodeAssembler::int_ptr_mul(
            &raw mut (*this).base.base.base_code_assembler,
            offset_in_words,
            CodeAssembler::int_ptr_constant(&raw mut (*this).base.base.base_code_assembler, TAGGED_SIZE as isize),
        );
        let is_inobject = CodeStubAssembler::is_set_word32::<{ BitFieldBool17::MASK_BOOL }>(
            &raw mut (*this).base.base,
            load_ic_handler,
        );
        let property_storage: TNode<HeapObject> = {
            rt::temp!(t, function_2<TNode<HeapObject>>);
            rt::temp!(t_2, function_2<TNode<HeapObject>>);
            function_2::<TNode<HeapObject>>::construct::<
                ProxyGetPropertyFastPathAssemblerGenerateProxyGetPropertyFastPathImplClosure,
            >(
                t.p(),
                ProxyGetPropertyFastPathAssemblerGenerateProxyGetPropertyFastPathImplClosure {
                    proxy_handler_obj: &raw mut proxy_handler_obj,
                },
            );
            CodeStubAssembler::select::<HeapObject, { PHI_MACHINE_REPRESENTATION_OF_HEAP_OBJECT as u8 }>(
                &raw mut (*this).base.base,
                is_inobject,
                t.live(),
                {
                    function_2::<TNode<HeapObject>>::construct::<
                        ProxyGetPropertyFastPathAssemblerGenerateProxyGetPropertyFastPathImplClosure_2,
                    >(
                        t_2.p(),
                        ProxyGetPropertyFastPathAssemblerGenerateProxyGetPropertyFastPathImplClosure_2 {
                            this_: this,
                            proxy_handler_obj: &raw mut proxy_handler_obj,
                        },
                    );
                    t_2.live()
                },
                BranchHint::None,
            )
        };
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_set_word32::<{ BitFieldBool18::MASK_BOOL }>(
                &raw mut (*this).base.base,
                load_ic_handler,
            )),
            miss,
            GotoHint::None,
        );
        let trap = CodeStubAssembler::load_object_field_int_ptr_t(&raw mut (*this).base.base, property_storage, offset);
        // CallIC
        {
            let maybe_call_ic_target = CodeStubAssembler::load_maybe_weak_object_field(
                &raw mut (*this).base.base,
                TNode::<HeapObject>::from_t_node_data_handler(handler),
                DataHandler::offset_of(LoadHandler::PROXY_TRAP_METHOD_DATA_INDEX - 1),
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_cleared(
                    &raw mut (*this).base.base,
                    maybe_call_ic_target,
                )),
                miss,
                GotoHint::None,
            );
            let call_ic_target = TNode::<Object>::from_t_node_heap_object(
                CodeStubAssembler::get_heap_object_assume_weak(&raw mut (*this).base.base, maybe_call_ic_target),
            );
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                    &raw mut (*this).base.base,
                    TNode::<UnionObject>::from_t_node_object(call_ic_target),
                    TNode::<UnionObject>::from_t_node_object(trap),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1634_VALUE.p() }),
                )),
                miss,
                GotoHint::None,
            );
            let counter =
                <CodeAssemblerCheckedNode<UnionHeapObject, true>>::to_smi_t_node(&mut CodeAssembler::cast_t_node::<
                    UnionHeapObject,
                >(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeStubAssembler::load_maybe_weak_object_field(
                        &raw mut (*this).base.base,
                        TNode::<HeapObject>::from_t_node_data_handler(handler),
                        DataHandler::offset_of(LoadHandler::PROXY_COUNTER_DATA_INDEX - 1),
                    ),
                    rt::EMPTY.as_ptr(),
                ));
            rt::object!(
                done_increment = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::smi_equal(
                    &raw mut (*this).base.base,
                    counter,
                    CodeAssembler::smi_constant_i32(&raw mut (*this).base.base.base_code_assembler, Smi::MAX_VALUE),
                )),
                done_increment,
                GotoHint::None,
            );
            let new_counter = CodeStubAssembler::smi_add(
                &raw mut (*this).base.base,
                counter,
                CodeAssembler::smi_constant_i32(&raw mut (*this).base.base.base_code_assembler, 1),
            );
            // DataHandler fields are 1-indexed for DataHandler::offset_of, so
            // subtract 1.
            CodeStubAssembler::store_object_field_no_write_barrier_i32::<
                Smi,
                { MachineRepresentationOf::<Smi>::VALUE as u8 },
            >(
                &raw mut (*this).base.base,
                TNode::<HeapObject>::from_t_node_data_handler(handler),
                DataHandler::offset_of(LoadHandler::PROXY_COUNTER_DATA_INDEX - 1),
                new_counter,
            );
            CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, done_increment);
            bind_2!(this, done_increment);
            let trap_function =
                <CodeAssemblerCheckedNode<Object, true>>::to_js_function_t_node(&mut CodeAssembler::cast_t_node::<
                    Object,
                >(
                    &raw mut (*this).base.base.base_code_assembler,
                    trap,
                    rt::EMPTY.as_ptr(),
                ));
            let proxy_receiver =
                <CodeAssemblerCheckedNode<HeapObject, true>>::to_js_any_t_node(&mut CodeAssembler::cast_t_node::<
                    HeapObject,
                >(
                    &raw mut (*this).base.base.base_code_assembler,
                    proxy_handler_obj,
                    rt::EMPTY.as_ptr(),
                ));
            let target_any =
                <CodeAssemblerCheckedNode<HeapObject, true>>::to_js_any_t_node(&mut CodeAssembler::cast_t_node::<
                    HeapObject,
                >(
                    &raw mut (*this).base.base.base_code_assembler,
                    target,
                    rt::EMPTY.as_ptr(),
                ));
            let result = TNode::<Object>::from_t_node_js_any(CodeStubAssembler::call_function_js_any(
                &raw mut (*this).base.base,
                context,
                trap_function,
                ConvertReceiverMode::NotNullOrUndefined,
                proxy_receiver,
                target_any,
                name,
                receiver,
            ));
            rt::object!(
                check_result = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeAssemblerLabelType::Deferred
                )
            );
            let new_target_map = CodeStubAssembler::load_map(&raw mut (*this).base.base, target);
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                    &raw mut (*this).base.base,
                    TNode::<UnionObject>::from_t_node_map(target_check_map),
                    TNode::<UnionObject>::from_t_node_map(new_target_map),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_954_VALUE.p() }),
                )),
                check_result,
                GotoHint::None,
            );
            CodeAssembler::return_(&raw mut (*this).base.base.base_code_assembler, result);
            bind_2!(this, check_result);
            ProxiesCodeStubAssembler::check_get_set_trap_result_access_kind(
                this as *mut ProxiesCodeStubAssembler,
                context,
                <CodeAssemblerCheckedNode<HeapObject, true>>::to_js_receiver_t_node(&mut CodeAssembler::cast_t_node::<
                    HeapObject,
                >(
                    &raw mut (*this).base.base.base_code_assembler,
                    target,
                    rt::EMPTY.as_ptr(),
                )),
                name,
                result,
                AccessKind::Get,
            );
            CodeAssembler::return_(&raw mut (*this).base.base.base_code_assembler, result);
        }
        bind_2!(this, miss);
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_the_hole_read_only(CodeStubAssembler::the_hole_constant(
                &raw mut (*this).base.base,
            )),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ProxiesCodeStubAssembler::destroy(this as *mut ProxiesCodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProxyGetPropertyFastPathAssemblerGenerateProxyGetPropertyFastPathImplClosure {
    pub proxy_handler_obj: *mut TNode<HeapObject>,
}

impl ProxyGetPropertyFastPathAssemblerGenerateProxyGetPropertyFastPathImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<HeapObject> { *(*this).proxy_handler_obj }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProxyGetPropertyFastPathAssemblerGenerateProxyGetPropertyFastPathImplClosure_2 {
    pub this_: *mut ProxyGetPropertyFastPathAssembler,
    pub proxy_handler_obj: *mut TNode<HeapObject>,
}

impl ProxyGetPropertyFastPathAssemblerGenerateProxyGetPropertyFastPathImplClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<HeapObject> {
        CodeStubAssembler::load_fast_properties(
            &raw mut (*(*this).this_).base.base,
            <CodeAssemblerCheckedNode<HeapObject, true>>::to_js_receiver_t_node(&mut CodeAssembler::cast_t_node::<
                HeapObject,
            >(
                &raw mut (*(*this).this_).base.base.base_code_assembler,
                *(*this).proxy_handler_obj,
                rt::EMPTY.as_ptr(),
            )),
            true,
        )
    }
}

impl ProxyGetPropertyFastPathAssembler {
    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_9,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        ProxiesCodeStubAssembler::construct(this as *mut ProxiesCodeStubAssembler, state);
    }
}

impl rt::Destroy for ProxyGetPropertyFastPathAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ProxyGetPropertyFastPathAssembler) { ProxyGetPropertyFastPathAssembler::destroy(this) }
}

impl Call<TNode<HeapObject>, 0> for ProxyGetPropertyFastPathAssemblerGenerateProxyGetPropertyFastPathImplClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<HeapObject> {
        ProxyGetPropertyFastPathAssemblerGenerateProxyGetPropertyFastPathImplClosure::call(this)
    }
}

impl Call<TNode<HeapObject>, 0> for ProxyGetPropertyFastPathAssemblerGenerateProxyGetPropertyFastPathImplClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<HeapObject> {
        ProxyGetPropertyFastPathAssemblerGenerateProxyGetPropertyFastPathImplClosure_2::call(this)
    }
}

impl Generate {
    pub unsafe fn ProxyGetPropertyTrapResultLazyDeoptContinuation(state: *mut CodeAssemblerState) {
        rt::object!(assembler = ProxyGetPropertyTrapResultLazyDeoptContinuationAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ProxyGetPropertyTrapResultLazyDeoptContinuation".as_ptr(),
            c"../../src/builtins/builtins-proxy-gen.cc".as_ptr(),
            547,
        );
        CodeStubAssembler::emit_builtin_prolog(
            &raw mut (*assembler).base.base,
            builtin::ProxyGetPropertyTrapResultLazyDeoptContinuation,
        );
        ProxyGetPropertyTrapResultLazyDeoptContinuationAssembler::generate_proxy_get_property_trap_result_lazy_deopt_continuation_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProxyGetPropertyTrapResultLazyDeoptContinuationAssembler {
    pub base: ProxiesCodeStubAssembler,
}

impl ProxyGetPropertyTrapResultLazyDeoptContinuationAssembler {
    pub unsafe fn generate_proxy_get_property_trap_result_lazy_deopt_continuation_impl(this: *mut Self) {
        let context = Self::parameter::<Context>(
            this,
            ProxyGetPropertyTrapResultLazyDeoptContinuationDescriptorParameterIndices::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1741_VALUE.p() }),
        );
        let target = Self::parameter::<JSReceiver>(
            this,
            ProxyGetPropertyTrapResultLazyDeoptContinuationDescriptorParameterIndices::Target,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_550_VALUE.p() }),
        );
        let key = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            ProxyGetPropertyTrapResultLazyDeoptContinuationDescriptorParameterIndices::Key,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_875_VALUE.p() }),
        );
        let trap_result = Self::parameter::<Object>(
            this,
            ProxyGetPropertyTrapResultLazyDeoptContinuationDescriptorParameterIndices::TrapResult,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_880_VALUE.p() }),
        );
        let name = <CodeAssemblerCheckedNode<Object, true>>::to_name_t_node(&mut CodeAssembler::cast_t_node::<Object>(
            &raw mut (*this).base.base.base_code_assembler,
            CodeAssembler::call_builtin_object::<UnionHeapNumberBigInt>(
                &raw mut (*this).base.base.base_code_assembler,
                builtin::ToName,
                TNode::<Object>::from_t_node_context(context),
                key,
            ),
            rt::EMPTY.as_ptr(),
        ));
        ProxiesCodeStubAssembler::check_get_set_trap_result_access_kind(
            this as *mut ProxiesCodeStubAssembler,
            context,
            target,
            name,
            trap_result,
            AccessKind::Get,
        );
        CodeAssembler::return_(&raw mut (*this).base.base.base_code_assembler, trap_result);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ProxiesCodeStubAssembler::destroy(this as *mut ProxiesCodeStubAssembler); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: ProxyGetPropertyTrapResultLazyDeoptContinuationDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        ProxiesCodeStubAssembler::construct(this as *mut ProxiesCodeStubAssembler, state);
    }
}

impl rt::Destroy for ProxyGetPropertyTrapResultLazyDeoptContinuationAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ProxyGetPropertyTrapResultLazyDeoptContinuationAssembler) {
        ProxyGetPropertyTrapResultLazyDeoptContinuationAssembler::destroy(this)
    }
}

impl Generate {
    pub unsafe fn ProxySetPropertyTrapResultLazyDeoptContinuation(state: *mut CodeAssemblerState) {
        rt::object!(assembler = ProxySetPropertyTrapResultLazyDeoptContinuationAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ProxySetPropertyTrapResultLazyDeoptContinuation".as_ptr(),
            c"../../src/builtins/builtins-proxy-gen.cc".as_ptr(),
            559,
        );
        CodeStubAssembler::emit_builtin_prolog(
            &raw mut (*assembler).base.base,
            builtin::ProxySetPropertyTrapResultLazyDeoptContinuation,
        );
        ProxySetPropertyTrapResultLazyDeoptContinuationAssembler::generate_proxy_set_property_trap_result_lazy_deopt_continuation_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProxySetPropertyTrapResultLazyDeoptContinuationAssembler {
    pub base: ProxiesCodeStubAssembler,
}

impl ProxySetPropertyTrapResultLazyDeoptContinuationAssembler {
    pub unsafe fn generate_proxy_set_property_trap_result_lazy_deopt_continuation_impl(this: *mut Self) {
        let context = Self::parameter::<Context>(
            this,
            ProxySetPropertyTrapResultLazyDeoptContinuationDescriptorParameterIndices::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1714_VALUE.p() }),
        );
        let target = Self::parameter::<JSReceiver>(
            this,
            ProxySetPropertyTrapResultLazyDeoptContinuationDescriptorParameterIndices::Target,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1352_VALUE.p() }),
        );
        let key = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            ProxySetPropertyTrapResultLazyDeoptContinuationDescriptorParameterIndices::Key,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1467_VALUE.p() }),
        );
        let value = Self::parameter::<Object>(
            this,
            ProxySetPropertyTrapResultLazyDeoptContinuationDescriptorParameterIndices::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1709_VALUE.p() }),
        );
        let language_mode = Self::parameter::<Smi>(
            this,
            ProxySetPropertyTrapResultLazyDeoptContinuationDescriptorParameterIndices::LanguageMode,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_897_VALUE.p() }),
        );
        let trap_result = Self::parameter::<Object>(
            this,
            ProxySetPropertyTrapResultLazyDeoptContinuationDescriptorParameterIndices::TrapResult,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_462_VALUE.p() }),
        );
        rt::object!(
            if_true = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_false = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeStubAssembler::branch_if_to_boolean_is_true(&raw mut (*this).base.base, trap_result, if_true, if_false);
        bind_2!(this, if_true);
        let name = <CodeAssemblerCheckedNode<Object, true>>::to_name_t_node(&mut CodeAssembler::cast_t_node::<Object>(
            &raw mut (*this).base.base.base_code_assembler,
            CodeAssembler::call_builtin_object::<UnionHeapNumberBigInt>(
                &raw mut (*this).base.base.base_code_assembler,
                builtin::ToName,
                TNode::<Object>::from_t_node_context(context),
                key,
            ),
            rt::EMPTY.as_ptr(),
        ));
        ProxiesCodeStubAssembler::check_get_set_trap_result_access_kind(
            this as *mut ProxiesCodeStubAssembler,
            context,
            target,
            name,
            value,
            AccessKind::Set,
        );
        CodeAssembler::return_(&raw mut (*this).base.base.base_code_assembler, value);
        bind_2!(this, if_false);
        {
            rt::object!(
                if_strict = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeAssemblerLabelType::Deferred
                )
            );
            rt::object!(
                if_sloppy = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            CodeAssembler::branch_integral_t(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::smi_equal(
                    &raw mut (*this).base.base,
                    language_mode,
                    CodeAssembler::smi_constant_language_mode(
                        &raw mut (*this).base.base.base_code_assembler,
                        LanguageMode::Strict,
                    ),
                )),
                if_strict,
                if_sloppy,
                BranchHint::None,
            );
            bind_2!(this, if_strict);
            let name =
                <CodeAssemblerCheckedNode<Object, true>>::to_name_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeAssembler::call_builtin_object::<UnionHeapNumberBigInt>(
                        &raw mut (*this).base.base.base_code_assembler,
                        builtin::ToName,
                        TNode::<Object>::from_t_node_context(context),
                        key,
                    ),
                    rt::EMPTY.as_ptr(),
                ));
            CodeStubAssembler::throw_type_error_object(
                &raw mut (*this).base.base,
                context,
                MessageTemplate::ProxyTrapReturnedFalsishFor,
                optional::<TNode<Object>>::from_v_6::<TNode<InternalizedString>, InternalizedString>(
                    CodeAssembler::heap_constant_no_hole::<InternalizedString>(
                        &raw mut (*this).base.base.base_code_assembler,
                        FactoryBase::<Factory>::set_string_2(Isolate::factory(CodeAssembler::isolate(
                            &raw const (*this).base.base.base_code_assembler,
                        )) as *mut FactoryBase<Factory>),
                    ),
                ),
                optional::<TNode<Object>>::from_v_6::<TNode<Name>, Name>(name),
                optional::<TNode<Object>>::from_nullopt_t(NULLOPT),
            );
            bind_2!(this, if_sloppy);
            CodeAssembler::return_(&raw mut (*this).base.base.base_code_assembler, value);
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ProxiesCodeStubAssembler::destroy(this as *mut ProxiesCodeStubAssembler); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: ProxySetPropertyTrapResultLazyDeoptContinuationDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        ProxiesCodeStubAssembler::construct(this as *mut ProxiesCodeStubAssembler, state);
    }
}

impl rt::Destroy for ProxySetPropertyTrapResultLazyDeoptContinuationAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ProxySetPropertyTrapResultLazyDeoptContinuationAssembler) {
        ProxySetPropertyTrapResultLazyDeoptContinuationAssembler::destroy(this)
    }
}
