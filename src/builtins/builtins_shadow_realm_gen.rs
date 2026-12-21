// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-shadow-realm-gen.cc

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::functional::{__policy_storage, function};
use crate::lib::optional::{NULLOPT, optional_3};
use crate::lib::source_location::source_location;
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_10, BitField};
use crate::src::base::flags::Flags;
use crate::src::builtins::builtins::Generate;
use crate::src::builtins::builtins_descriptors::{
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_15,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_60,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_61,
};
use crate::src::builtins::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_1108_VALUE, SOURCE_LOCATION_IMPL_1190_VALUE, SOURCE_LOCATION_IMPL_1198_VALUE,
    SOURCE_LOCATION_IMPL_1230_VALUE, SOURCE_LOCATION_IMPL_1331_VALUE, SOURCE_LOCATION_IMPL_1369_VALUE,
    SOURCE_LOCATION_IMPL_1407_VALUE, SOURCE_LOCATION_IMPL_1412_VALUE, SOURCE_LOCATION_IMPL_1576_VALUE,
    SOURCE_LOCATION_IMPL_1735_VALUE, SOURCE_LOCATION_IMPL_1917_VALUE, SOURCE_LOCATION_IMPL_210_VALUE,
    SOURCE_LOCATION_IMPL_241_VALUE, SOURCE_LOCATION_IMPL_461_VALUE, SOURCE_LOCATION_IMPL_504_VALUE,
    SOURCE_LOCATION_IMPL_53_VALUE,
};
use crate::src::codegen::code_stub_assembler::{
    AllocationFlag, CodeStubArguments, CodeStubAssembler, IndexAdvanceMode, SlackTrackingMode,
};
use crate::src::codegen::interface_descriptors::{
    ArrayIncludesHoleyDoublesDescriptorParameterIndices_22, CallTrampolineDescriptorParameterIndices,
};
use crate::src::codegen::tnode::{
    Int32T, IntPtrT, MACHINE_REPRESENTATION_OF_VALUE_2, MACHINE_REPRESENTATION_OF_VALUE_3, MachineTypeOf_2,
    PHI_MACHINE_REPRESENTATION_OF_OBJECT, TNode,
};
use crate::src::common::globals::{BranchHint, GotoHint, int31_t};
use crate::src::common::message_template::MessageTemplate;
use crate::src::compiler::code_assembler::{
    CheckBounds, CodeAssembler, CodeAssemblerLabel, CodeAssemblerLabelType, CodeAssemblerState, ScopedExceptionHandler,
    TypedCodeAssemblerVariable, cast,
};
use crate::src::objects::contexts::{Context, ContextField, NativeContext};
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::elements_kind::ElementsKind;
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
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::union::{JSAny, Union};
use crate::src::roots::roots::RootIndex;
use crate::src::runtime::runtime::FunctionId;
use crate::src::wasm::wasm_objects::WasmStruct;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShadowRealmBuiltinsAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(ShadowRealmBuiltinsAssembler, base: CodeStubAssembler);

impl ShadowRealmBuiltinsAssembler {
    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

pub type ImportValueFulfilledFunctionContextSlot = u32;
impl ShadowRealmBuiltinsAssembler {
    pub const EVAL_CONTEXT_SLOT: ImportValueFulfilledFunctionContextSlot = ContextField::MIN_CONTEXT_SLOTS as u32;
    pub const SPECIFIER_SLOT: ImportValueFulfilledFunctionContextSlot = Self::EVAL_CONTEXT_SLOT + 1;
    pub const EXPORT_NAME_SLOT: ImportValueFulfilledFunctionContextSlot = Self::SPECIFIER_SLOT + 1;
    pub const CONTEXT_LENGTH: ImportValueFulfilledFunctionContextSlot = Self::EXPORT_NAME_SLOT + 1;

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    pub unsafe fn allocate_js_wrapped_function(
        &self,
        context: TNode<Context>,
        target: TNode<Object>,
    ) -> TNode<JSObject> {
        let native_context = self.load_native_context(context);
        let map = cast!(
            self,
            self.base_torque_generated_exported_macros_assembler.LoadContextElementNoCell_3(
                TNode::from_t_node_native_context(native_context),
                ContextField::WRAPPED_FUNCTION_MAP_INDEX as i32
            ),
            Object,
            Map
        );
        let wrapped = self.allocate_js_object_from_map(
            map,
            optional_3::from_nullopt_t(NULLOPT),
            optional_3::from_nullopt_t(NULLOPT),
            <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
            SlackTrackingMode::NoSlackTracking,
        );
        self.store_object_field_no_write_barrier_i32::<Object, { MACHINE_REPRESENTATION_OF_VALUE_3 as u8 }>(
            TNode::from_t_node_js_object(wrapped),
            offset_of!(JSWrappedFunction, wrapped_target_function) as i32,
            target,
        );
        self.store_object_field_no_write_barrier_i32::<Context, { MACHINE_REPRESENTATION_OF_VALUE_2 as u8 }>(
            TNode::from_t_node_js_object(wrapped),
            offset_of!(JSWrappedFunction, context) as i32,
            context,
        );
        wrapped
    }

    pub unsafe fn create_import_value_fulfilled_function_context(
        &self,
        caller_context: TNode<NativeContext>,
        eval_context: TNode<NativeContext>,
        specifier: TNode<String>,
        export_name: TNode<String>,
    ) -> TNode<Context> {
        let context = self
            .base_torque_generated_exported_macros_assembler
            .AllocateSyntheticFunctionContext(caller_context, int31_t::new(Self::CONTEXT_LENGTH as i32));
        self.store_context_element_no_write_barrier(
            context,
            Self::EVAL_CONTEXT_SLOT as i32,
            TNode::from_t_node_native_context(eval_context),
        );
        self.store_context_element_no_write_barrier(
            context,
            Self::SPECIFIER_SLOT as i32,
            TNode::from_t_node_string(specifier),
        );
        self.store_context_element_no_write_barrier(
            context,
            Self::EXPORT_NAME_SLOT as i32,
            TNode::from_t_node_string(export_name),
        );
        context
    }

    pub unsafe fn allocate_import_value_fulfilled_function(
        &self,
        caller_context: TNode<NativeContext>,
        eval_context: TNode<NativeContext>,
        specifier: TNode<String>,
        export_name: TNode<String>,
    ) -> TNode<JSFunction> {
        let function_context =
            self.create_import_value_fulfilled_function_context(caller_context, eval_context, specifier, export_name);
        self.allocate_root_function_with_context_root_index(
            RootIndex::ShadowRealmImportValueFulfilledSharedFun,
            function_context,
            optional_3::new(),
        )
    }

    pub unsafe fn check_accessor(
        &self,
        array: TNode<DescriptorArray>,
        index: TNode<IntPtrT>,
        name: TNode<Name>,
        bailout: Ptr<CodeAssemblerLabel>,
    ) {
        let key = self.load_key_by_descriptor_entry(array, index);
        self.goto_if_not(
            TNode::from_t_node(self.tagged_equal(
                TNode::from_t_node_name(key),
                TNode::from_t_node_name(name),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1190_VALUE.p() }),
            )),
            bailout,
            GotoHint::None,
        );
        let value = self.load_value_by_descriptor_entry(array, index);
        self.goto_if_not(
            TNode::from_t_node(
                self.base_torque_generated_exported_macros_assembler
                    .IsAccessorInfo(cast!(self, value, Object, HeapObject)),
            ),
            bailout,
            GotoHint::None,
        );
    }

    pub unsafe fn shadow_realm_throw(
        &self,
        context: TNode<Context>,
        fallback_message: MessageTemplate,
        exception: TNode<Object>,
    ) {
        let template_index = self.smi_constant_i32(fallback_message as i32);
        self.call_runtime_object_t_node::<Object, Smi>(
            FunctionId::ShadowRealmThrow,
            TNode::from_t_node_context(context),
            template_index,
            exception,
        );
        self.unreachable();
    }
}

impl Generate {
    /// https://tc39.es/proposal-shadowrealm/#sec-getwrappedvalue
    pub unsafe fn ShadowRealmGetWrappedValue(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // https://tc39.es/proposal-shadowrealm/#sec-getwrappedvalue
        rt::object!(assembler = ShadowRealmGetWrappedValueAssembler::construct(state));
        state.set_initial_debug_information(
            c"ShadowRealmGetWrappedValue".p(),
            c"../../src/builtins/builtins-shadow-realm-gen.cc".p(),
            110,
        );
        assembler.emit_builtin_prolog(builtin::ShadowRealmGetWrappedValue);
        assembler.generate_shadow_realm_get_wrapped_value_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShadowRealmGetWrappedValueAssembler {
    pub base: ShadowRealmBuiltinsAssembler,
}

rt::derives!(ShadowRealmGetWrappedValueAssembler, base: ShadowRealmBuiltinsAssembler);

impl ShadowRealmGetWrappedValueAssembler {
    pub unsafe fn generate_shadow_realm_get_wrapped_value_impl(&self) {
        let context = self.parameter::<Context>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_22::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1412_VALUE.p() }),
        );
        let creation_context = self.parameter::<Context>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_22::CreationContext,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1108_VALUE.p() }),
        );
        let target_context = self.parameter::<Context>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_22::TargetContext,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1198_VALUE.p() }),
        );
        let value = self.parameter::<Object>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_22::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1917_VALUE.p() }),
        );
        rt::object!(
            if_primitive =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_callable =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            unwrap = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            wrap = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            slow_wrap = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            bailout = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        // 2. Return value.
        self.goto_if(
            TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(value))),
            if_primitive,
            GotoHint::None,
        );
        self.goto_if_not(
            TNode::from_t_node(self.js_any_is_not_primitive(cast!(self, value, Object, HeapObject))),
            if_primitive,
            GotoHint::None,
        );
        // 1. If Type(value) is Object, then
        // 1a. If IsCallable(value) is false, throw a TypeError exception.
        // 1b. Return ? WrappedFunctionCreate(callerRealm, value).
        self.branch_integral_t(
            TNode::from_t_node(self.is_callable(cast!(self, value, Object, HeapObject))),
            if_callable,
            bailout,
            BranchHint::None,
        );
        self.bind(if_primitive);
        self.return_(value);
        self.bind(if_callable);
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            target = TypedCodeAssemblerVariable::<Object>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 }>(
                self.base_code_assembler.p()
            )
        );
        target.assign(value);
        // WrappedFunctionCreate
        // https://tc39.es/proposal-shadowrealm/#sec-wrappedfunctioncreate
        self.branch_integral_t(
            TNode::from_t_node(self.is_js_wrapped_function(cast!(self, value, Object, HeapObject))),
            unwrap,
            wrap,
            BranchHint::None,
        );
        self.bind(unwrap);
        // The intermediate wrapped functions are not user-visible. And calling a
        // wrapped function won't cause a side effect in the creation realm.
        // Unwrap here to avoid nested unwrapping at the call site.
        let target_wrapped_function = cast!(self, value, Object, JSWrappedFunction);
        target.assign(self.load_object_field(
            TNode::<HeapObject>::from_t_node_js_wrapped_function(target_wrapped_function),
            offset_of!(JSWrappedFunction, wrapped_target_function) as i32,
        ));
        self.goto(wrap);
        self.bind(wrap);
        // Disallow wrapping of slow-mode functions. We need to figure out
        // whether the length and name property are in the original state.
        let map = self.load_map(cast!(self, target.value(), Object, HeapObject));
        self.goto_if(TNode::from_t_node(self.is_dictionary_map(map)), slow_wrap, GotoHint::None);
        // Check whether the length and name properties are still present as
        // AccessorInfo objects. If so, their value can be recomputed even if
        // the actual value on the object changes.
        let bit_field3 = self.load_map_bit_field3(map);
        let number_of_own_descriptors = self.signed_word_t(TNode::from_t_node_uint_ptr_t(self.decode_word_from_word32::<i32, 10, 10, u32, { BIT_FIELD_SHIFT_10 }, { <BitField<i32, 10, 10>>::MASK_I32 }>(TNode::from_t_node_uint32_t(bit_field3))));
        self.goto_if(
            TNode::from_t_node(self.int_ptr_less_than(
                TNode::from_t_node_int_ptr_t(number_of_own_descriptors),
                TNode::from_t_node_int_ptr_t(
                    self.int_ptr_constant(JSFunction::MIN_DESCRIPTORS_FOR_FAST_BIND_AND_WRAP as isize),
                ),
            )),
            slow_wrap,
            GotoHint::None,
        );
        // We don't need to check the exact accessor here because the only case
        // custom accessor arise is with function templates via API, and in that
        // case the object is in dictionary mode

        let descriptors = cast!(self, self.base_torque_generated_exported_macros_assembler.LoadMapInstanceDescriptors(map), Union<DescriptorArray, WasmStruct>, DescriptorArray);
        self.check_accessor(
            descriptors,
            self.int_ptr_constant(JSFunctionOrBoundFunctionOrWrappedFunction::LENGTH_DESCRIPTOR_INDEX as isize),
            TNode::from_t_node_internalized_string_read_only(self.length_string_constant()),
            slow_wrap,
        );
        self.check_accessor(
            descriptors,
            self.int_ptr_constant(JSFunctionOrBoundFunctionOrWrappedFunction::NAME_DESCRIPTOR_INDEX as isize),
            TNode::from_t_node_internalized_string_read_only(self.name_string_constant()),
            slow_wrap,
        );
        // Verify that prototype matches the function prototype of the target
        // context.
        let prototype = TNode::<Object>::from_t_node_js_prototype(self.load_map_prototype(map));
        let function_map = self
            .base_torque_generated_exported_macros_assembler
            .LoadContextElementNoCell_3(target_context, ContextField::WRAPPED_FUNCTION_MAP_INDEX as i32);
        let function_prototype =
            TNode::<Object>::from_t_node_js_prototype(self.load_map_prototype(cast!(self, function_map, Object, Map)));
        self.goto_if(
            TNode::from_t_node(self.tagged_not_equal(
                TNode::from_t_node_object(prototype),
                TNode::from_t_node_object(function_prototype),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1369_VALUE.p() }),
            )),
            slow_wrap,
            GotoHint::None,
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
        let wrapped = self.allocate_js_wrapped_function(creation_context, target.value());
        // 9. Return wrapped.
        self.return_(TNode::from_t_node_js_object(wrapped));
        self.bind(slow_wrap);
        self.return_(self.call_runtime_object_t_node::<Object, Context>(
            FunctionId::ShadowRealmWrappedFunctionCreate,
            TNode::from_t_node_context(context),
            creation_context,
            target.value(),
        ));
        self.bind(bailout);
        self.throw_type_error_object(
            context,
            MessageTemplate::NotCallable,
            optional_3::from_value_2(value),
            optional_3::from_nullopt_t(NULLOPT),
            optional_3::from_nullopt_t(NULLOPT),
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { ShadowRealmBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_22,
        loc: SourceLocation,
    ) -> TNode<T> {
        // https://tc39.es/proposal-shadowrealm/#sec-getwrappedvalue
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        ShadowRealmBuiltinsAssembler::construct(self, state);
        // https://tc39.es/proposal-shadowrealm/#sec-getwrappedvalue
    }
}

impl rt::Destroy for ShadowRealmGetWrappedValueAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ShadowRealmGetWrappedValueAssembler) {
        ShadowRealmGetWrappedValueAssembler::destroy(&*this)
    }
}

impl Generate {
    /// https://tc39.es/proposal-shadowrealm/#sec-wrapped-function-exotic-objects-call-thisargument-argumentslist
    pub unsafe fn CallWrappedFunction(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // https://tc39.es/proposal-shadowrealm/#sec-wrapped-function-exotic-objects-call-thisargument-argumentslist
        rt::object!(assembler = CallWrappedFunctionAssembler::construct(state));
        state.set_initial_debug_information(
            c"CallWrappedFunction".p(),
            c"../../src/builtins/builtins-shadow-realm-gen.cc".p(),
            220,
        );
        assembler.emit_builtin_prolog(builtin::CallWrappedFunction);
        assembler.generate_call_wrapped_function_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallWrappedFunctionAssembler {
    pub base: ShadowRealmBuiltinsAssembler,
}

rt::derives!(CallWrappedFunctionAssembler, base: ShadowRealmBuiltinsAssembler);

impl CallWrappedFunctionAssembler {
    pub unsafe fn generate_call_wrapped_function_impl(&self) {
        let argc = self.unchecked_parameter(CallTrampolineDescriptorParameterIndices::ActualArgumentsCount);
        let argc_ptr = self.change_int32_to_int_ptr(TNode::from_t_node_int32_t(argc));
        let wrapped_function = self.parameter::<JSWrappedFunction>(
            CallTrampolineDescriptorParameterIndices::Function,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1230_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            CallTrampolineDescriptorParameterIndices::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_53_VALUE.p() }),
        );
        self.perform_stack_check(context);
        rt::object!(
            call_exception =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            target_not_callable =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        // 1. Let target be F.[[WrappedTargetFunction]].
        let target = cast!(
            self,
            self.load_object_field(
                TNode::<HeapObject>::from_t_node_js_wrapped_function(wrapped_function),
                offset_of!(JSWrappedFunction, wrapped_target_function) as i32
            ),
            Object,
            JSReceiver
        );
        // 2. Assert: IsCallable(target) is true.
        // 4. Let callerRealm be ? GetFunctionRealm(F).
        let mut caller_context = self.load_object_field_as::<Context, MachineTypeOf_2<Context>>(
            TNode::<HeapObject>::from_t_node_js_wrapped_function(wrapped_function),
            offset_of!(JSWrappedFunction, context) as i32,
        );
        // 3. Let targetRealm be ? GetFunctionRealm(target).
        let target_context = TNode::<Context>::from_t_node_native_context(self.get_function_realm(
            caller_context,
            target,
            target_not_callable,
        ));
        // 5. NOTE: Any exception objects produced after this point are associated
        // with callerRealm.

        rt::local!(args = CodeStubArguments::construct(self.base.base.p(), argc_ptr));
        let receiver = TNode::<Object>::from_t_node_js_any(args.get_receiver());
        // 6. Let wrappedArgs be a new empty List.
        let wrapped_args = cast!(
            self,
            self.allocate_fixed_array_int_ptr_t(
                ElementsKind::PACKED_ELEMENTS,
                argc_ptr,
                <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
                optional_3::from_nullopt_t(NULLOPT)
            ),
            FixedArrayBase,
            FixedArray
        );
        // Fill the fixed array so that heap verifier doesn't complain about it.
        self.fill_fixed_array_with_value(
            ElementsKind::PACKED_ELEMENTS,
            wrapped_args,
            self.int_ptr_constant(0),
            argc_ptr,
            RootIndex::UndefinedValue,
        );
        // 8. Let wrappedThisArgument to ? GetWrappedValue(targetRealm, thisArgument).
        // Create wrapped value in the target realm.
        let wrapped_receiver = self.call_builtin_with_3_args::<Object, Context, Context, Object>(
            builtin::ShadowRealmGetWrappedValue,
            TNode::from_t_node_context(caller_context),
            target_context,
            caller_context,
            receiver,
        );
        self.store_fixed_array_element_object(
            wrapped_args,
            0,
            wrapped_receiver,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            CheckBounds::Always,
        );
        // 7. For each element arg of argumentsList, do
        self.build_fast_loop(
            self.int_ptr_constant(0),
            args.get_length_without_receiver(),
            Ptr::to(
                &mut rt::scoped::<function<*const __policy_storage, *mut TNode<IntPtrT>>>(rt::function!({
                    let caller_context = caller_context.p();
                    let target_context = target_context.p();
                    move |index: *mut TNode<IntPtrT>| {
                        let index = *index;
                        // 7a. Let wrappedValue be ? GetWrappedValue(targetRealm, arg).
                        // Create wrapped value in the target realm.
                        let wrapped_value = self.call_builtin_with_3_args::<Object, Context, Context, JSAny>(
                            builtin::ShadowRealmGetWrappedValue,
                            TNode::from_t_node_context(*caller_context),
                            *target_context,
                            *caller_context,
                            args.at_index(index),
                        );
                        // 7b. Append wrappedValue to wrappedArgs.
                        self.store_fixed_array_element_t_node_object::<IntPtrT>(
                            wrapped_args,
                            self.int_ptr_add(index, self.int_ptr_constant(1)),
                            wrapped_value,
                            WriteBarrierMode::UPDATE_WRITE_BARRIER,
                            0,
                            CheckBounds::Always,
                        );
                    }
                }))
                .0,
            ),
            1,
            CodeStubAssembler::NO_LOOP_UNROLLING,
            IndexAdvanceMode::Post,
        );
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_exception = TypedCodeAssemblerVariable::<Object>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(self.base_code_assembler.p())
        );
        let result: TNode<Object> = {
            rt::object!(
                handler = ScopedExceptionHandler::construct_code_assembler_label(
                    self.base_code_assembler.p(),
                    call_exception,
                    var_exception
                )
            );
            let args_count = self.int32_constant(0); // args already on the stack
            // 9. Let result be the Completion Record of Call(target,
            // wrappedThisArgument, wrappedArgs).
            self.call_builtin_with_4_args::<Object, JSReceiver, Int32T, Int32T, FixedArray>(
                builtin::CallVarargs,
                TNode::from_t_node_context(target_context),
                target,
                args_count,
                argc,
                wrapped_args,
            )
        };
        // 10. If result.[[Type]] is normal or result.[[Type]] is return, then
        // 10a. Return ? GetWrappedValue(callerRealm, result.[[Value]]).
        let wrapped_result = self.call_builtin_with_3_args::<JSAny, Context, Context, Object>(
            builtin::ShadowRealmGetWrappedValue,
            TNode::from_t_node_context(caller_context),
            caller_context,
            target_context,
            result,
        );
        args.pop_and_return(wrapped_result);
        // 11. Else,
        self.bind(call_exception);
        // 11a. Throw a TypeError exception.
        self.shadow_realm_throw(context, MessageTemplate::CallWrappedFunctionThrew, var_exception.value());
        self.bind(target_not_callable);
        // A wrapped value should not be non-callable.
        self.unreachable();
    }

    #[inline]
    pub unsafe fn destroy(&self) { ShadowRealmBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        ShadowRealmBuiltinsAssembler::construct(self, state);
        // https://tc39.es/proposal-shadowrealm/#sec-wrapped-function-exotic-objects-call-thisargument-argumentslist
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: CallTrampolineDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T> {
        // https://tc39.es/proposal-shadowrealm/#sec-wrapped-function-exotic-objects-call-thisargument-argumentslist
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(&self, index: CallTrampolineDescriptorParameterIndices) -> TNode<Int32T> {
        // https://tc39.es/proposal-shadowrealm/#sec-wrapped-function-exotic-objects-call-thisargument-argumentslist
        CodeAssembler::unchecked_parameter::<Int32T>(self, index as i32)
    }
}

impl rt::Destroy for CallWrappedFunctionAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallWrappedFunctionAssembler) { CallWrappedFunctionAssembler::destroy(&*this) }
}

impl Generate {
    /// https://tc39.es/proposal-shadowrealm/#sec-shadowrealm.prototype.importvalue
    pub unsafe fn ShadowRealmPrototypeImportValue(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // https://tc39.es/proposal-shadowrealm/#sec-shadowrealm.prototype.importvalue
        rt::object!(assembler = ShadowRealmPrototypeImportValueAssembler::construct(state));
        state.set_initial_debug_information(
            c"ShadowRealmPrototypeImportValue".p(),
            c"../../src/builtins/builtins-shadow-realm-gen.cc".p(),
            310,
        );
        assembler.emit_builtin_prolog(builtin::ShadowRealmPrototypeImportValue);
        assembler.generate_shadow_realm_prototype_import_value_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShadowRealmPrototypeImportValueAssembler {
    pub base: ShadowRealmBuiltinsAssembler,
}

rt::derives!(ShadowRealmPrototypeImportValueAssembler, base: ShadowRealmBuiltinsAssembler);

impl ShadowRealmPrototypeImportValueAssembler {
    pub unsafe fn generate_shadow_realm_prototype_import_value_impl(&self) {
        let method_name = c"ShadowRealm.prototype.importValue".p();
        let context = self.parameter::<Context>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_15::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1576_VALUE.p() }),
        );
        // 1. Let O be this value.
        let o = self.parameter::<Object>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_15::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1407_VALUE.p() }),
        );
        // 2. Perform ? ValidateShadowRealmObject(O).
        self.throw_if_not_instance_type(context, o, instance_types::JS_SHADOW_REALM_TYPE, method_name);
        // 3. Let specifierString be ? ToString(specifier).
        let specifier = self.parameter::<Object>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_15::Specifier,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1735_VALUE.p() }),
        );
        let specifier_string = self.to_string_inline(context, specifier);
        // 4. Let exportNameString be ? ToString(exportName).
        let export_name = self.parameter::<Object>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_15::ExportName,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_241_VALUE.p() }),
        );
        let export_name_string = self.to_string_inline(context, export_name);
        // 5. Let callerRealm be the current Realm Record.
        let caller_context = self.load_native_context(context);
        // 6. Let evalRealm be O.[[ShadowRealm]].
        // 7. Let evalContext be O.[[ExecutionContext]].
        let eval_context = cast!(
            self,
            self.load_object_field(
                cast!(self, o, Object, HeapObject),
                offset_of!(JSShadowRealm, native_context) as i32
            ),
            Object,
            NativeContext
        );
        // 8. Return ? ShadowRealmImportValue(specifierString, exportNameString,
        // callerRealm, evalRealm, evalContext).
        let result = self.import_value(caller_context, eval_context, specifier_string, export_name_string);
        self.return_(result);
    }

    #[inline]
    pub unsafe fn destroy(&self) { ShadowRealmBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_15,
        loc: SourceLocation,
    ) -> TNode<T> {
        // https://tc39.es/proposal-shadowrealm/#sec-shadowrealm.prototype.importvalue
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        ShadowRealmBuiltinsAssembler::construct(self, state);
        // https://tc39.es/proposal-shadowrealm/#sec-shadowrealm.prototype.importvalue
    }
}

impl rt::Destroy for ShadowRealmPrototypeImportValueAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ShadowRealmPrototypeImportValueAssembler) {
        ShadowRealmPrototypeImportValueAssembler::destroy(&*this)
    }
}

impl ShadowRealmBuiltinsAssembler {
    /// https://tc39.es/proposal-shadowrealm/#sec-shadowrealmimportvalue
    pub unsafe fn import_value(
        &self,
        caller_context: TNode<NativeContext>,
        eval_context: TNode<NativeContext>,
        specifier: TNode<String>,
        export_name: TNode<String>,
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
        let inner_capability = self.call_runtime_with_arg_2::<Object, String>(
            FunctionId::ShadowRealmImportValue,
            TNode::from_t_node_native_context(eval_context),
            specifier,
        );
        // 9. Let steps be the steps of an ExportGetter function as described below.
        // 10. Let onFulfilled be ! CreateBuiltinFunction(steps, 1, "", «
        // [[ExportNameString]] », callerRealm).
        // 11. Set onFulfilled.[[ExportNameString]] to exportNameString.
        let on_fulfilled =
            self.allocate_import_value_fulfilled_function(caller_context, eval_context, specifier, export_name);
        let on_rejected = cast!(
            self,
            self.base_torque_generated_exported_macros_assembler.LoadContextElementNoCell_3(
                TNode::from_t_node_native_context(caller_context),
                ContextField::SHADOW_REALM_IMPORT_VALUE_REJECTED_INDEX as i32
            ),
            Object,
            JSFunction
        );
        // 12. Let promiseCapability be ! NewPromiseCapability(%Promise%).
        let promise = self
            .base_torque_generated_exported_macros_assembler
            .NewJSPromise_2(TNode::from_t_node_native_context(caller_context));
        // 13. Return ! PerformPromiseThen(innerCapability.[[Promise]], onFulfilled,
        // callerRealm.[[Intrinsics]].[[%ThrowTypeError%]], promiseCapability).
        self.call_builtin_with_4_args::<Object, Object, JSFunction, JSFunction, JSPromise>(
            builtin::PerformPromiseThen,
            TNode::from_t_node_native_context(caller_context),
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
        let state = Ptr::new(state);
        // ExportGetter of
        // https://tc39.es/proposal-shadowrealm/#sec-shadowrealmimportvalue
        rt::object!(assembler = ShadowRealmImportValueFulfilledAssembler::construct(state));
        state.set_initial_debug_information(
            c"ShadowRealmImportValueFulfilled".p(),
            c"../../src/builtins/builtins-shadow-realm-gen.cc".p(),
            375,
        );
        assembler.emit_builtin_prolog(builtin::ShadowRealmImportValueFulfilled);
        assembler.generate_shadow_realm_import_value_fulfilled_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShadowRealmImportValueFulfilledAssembler {
    pub base: ShadowRealmBuiltinsAssembler,
}

rt::derives!(ShadowRealmImportValueFulfilledAssembler, base: ShadowRealmBuiltinsAssembler);

impl ShadowRealmImportValueFulfilledAssembler {
    pub unsafe fn generate_shadow_realm_import_value_fulfilled_impl(&self) {
        // An ExportGetter function is an anonymous built-in function with a
        // [[ExportNameString]] internal slot. When an ExportGetter function is called
        // with argument exports, it performs the following steps:
        // 8. Let realm be f.[[Realm]].
        let context = self.parameter::<Context>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_60::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_461_VALUE.p() }),
        );
        let eval_context = cast!(
            self,
            self.base_torque_generated_exported_macros_assembler
                .LoadContextElementNoCell_3(context, ShadowRealmBuiltinsAssembler::EVAL_CONTEXT_SLOT as i32),
            Object,
            Context
        );
        rt::object!(
            get_export_exception =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        // 2. Let f be the active function object.
        // 3. Let string be f.[[ExportNameString]].
        // 4. Assert: Type(string) is String.
        let export_name_string = cast!(
            self,
            self.base_torque_generated_exported_macros_assembler
                .LoadContextElementNoCell_3(context, ShadowRealmBuiltinsAssembler::EXPORT_NAME_SLOT as i32),
            Object,
            String
        );
        let exports_arg = self.parameter::<JSAny>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_60::Exports,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_210_VALUE.p() }),
        );
        // 1. Assert: exports is a module namespace exotic object.
        // Spec issue: https://github.com/tc39/proposal-shadowrealm/issues/424
        self.goto_if_not(
            TNode::from_t_node(
                self.base_torque_generated_exported_macros_assembler
                    .IsJSModuleNamespace(TNode::from_t_node_js_any(exports_arg)),
            ),
            get_export_exception,
            GotoHint::None,
        );
        let exports = cast!(self, exports_arg, JSAny, JSModuleNamespace);
        // 5. Let hasOwn be ? HasOwnProperty(exports, string).
        // 6. If hasOwn is false, throw a TypeError exception.
        // 7. Let value be ? Get(exports, string).

        // The only exceptions thrown by Runtime::GetModuleNamespaceExport are
        // either the export is not found or the module is not initialized.
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_exception = TypedCodeAssemblerVariable::<Object>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(self.base_code_assembler.p())
        );
        let value: TNode<Object> = {
            rt::object!(
                handler = ScopedExceptionHandler::construct_code_assembler_label(
                    self.base_code_assembler.p(),
                    get_export_exception,
                    var_exception
                )
            );
            self.call_runtime_with_2_args_2::<Object, JSModuleNamespace, String>(
                FunctionId::GetModuleNamespaceExport,
                TNode::from_t_node_context(eval_context),
                exports,
                export_name_string,
            )
        };
        // 9. Return ? GetWrappedValue(realm, value).
        let caller_context = self.load_native_context(context);
        let wrapped_result = self.call_builtin_with_3_args::<Object, NativeContext, Context, Object>(
            builtin::ShadowRealmGetWrappedValue,
            TNode::from_t_node_native_context(caller_context),
            caller_context,
            eval_context,
            value,
        );
        self.return_(wrapped_result);
        self.bind(get_export_exception);
        let specifier_string = cast!(
            self,
            self.base_torque_generated_exported_macros_assembler
                .LoadContextElementNoCell_3(context, ShadowRealmBuiltinsAssembler::SPECIFIER_SLOT as i32),
            Object,
            String
        );
        self.throw_type_error_object(
            context,
            MessageTemplate::UnresolvableExport,
            optional_3::from_value_3::<_, String>(specifier_string),
            optional_3::from_value_3::<_, String>(export_name_string),
            optional_3::from_nullopt_t(NULLOPT),
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { ShadowRealmBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_60,
        loc: SourceLocation,
    ) -> TNode<T> {
        // ExportGetter of
        // https://tc39.es/proposal-shadowrealm/#sec-shadowrealmimportvalue
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        ShadowRealmBuiltinsAssembler::construct(self, state);
        // ExportGetter of
        // https://tc39.es/proposal-shadowrealm/#sec-shadowrealmimportvalue
    }
}

impl rt::Destroy for ShadowRealmImportValueFulfilledAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ShadowRealmImportValueFulfilledAssembler) {
        ShadowRealmImportValueFulfilledAssembler::destroy(&*this)
    }
}

impl Generate {
    pub unsafe fn ShadowRealmImportValueRejected(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = ShadowRealmImportValueRejectedAssembler::construct(state));
        state.set_initial_debug_information(
            c"ShadowRealmImportValueRejected".p(),
            c"../../src/builtins/builtins-shadow-realm-gen.cc".p(),
            429,
        );
        assembler.emit_builtin_prolog(builtin::ShadowRealmImportValueRejected);
        assembler.generate_shadow_realm_import_value_rejected_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShadowRealmImportValueRejectedAssembler {
    pub base: ShadowRealmBuiltinsAssembler,
}

rt::derives!(ShadowRealmImportValueRejectedAssembler, base: ShadowRealmBuiltinsAssembler);

impl ShadowRealmImportValueRejectedAssembler {
    pub unsafe fn generate_shadow_realm_import_value_rejected_impl(&self) {
        let context = self.parameter::<Context>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_61::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_504_VALUE.p() }),
        );
        let exception = self.parameter::<Object>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_61::Exception,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1331_VALUE.p() }),
        );
        self.shadow_realm_throw(context, MessageTemplate::ImportShadowRealmRejected, exception);
    }

    #[inline]
    pub unsafe fn destroy(&self) { ShadowRealmBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_61,
        loc: SourceLocation,
    ) -> TNode<T> {
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        ShadowRealmBuiltinsAssembler::construct(self, state);
    }
}

impl rt::Destroy for ShadowRealmImportValueRejectedAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ShadowRealmImportValueRejectedAssembler) {
        ShadowRealmImportValueRejectedAssembler::destroy(&*this)
    }
}
