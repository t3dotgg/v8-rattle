// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-shadow-realm-gen.cc

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::gen_::torque_generated::exported_macros_assembler::TorqueGeneratedExportedMacrosAssembler;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::functional::{__policy_storage, function};
use crate::lib::optional::{NULLOPT, optional};
use crate::lib::source_location::source_location;
use crate::lib::type_traits::CallWithArgs;
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_10, BitField};
use crate::src::base::flags::Flags;
use crate::src::builtins::builtins::Generate;
use crate::src::builtins::builtins_array_gen::Parameter;
use crate::src::builtins::builtins_descriptors::{
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_15,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_60,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_61,
};
use crate::src::builtins::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_1032_VALUE, SOURCE_LOCATION_IMPL_1089_VALUE, SOURCE_LOCATION_IMPL_1096_VALUE,
    SOURCE_LOCATION_IMPL_1097_VALUE, SOURCE_LOCATION_IMPL_1461_VALUE, SOURCE_LOCATION_IMPL_1714_VALUE,
    SOURCE_LOCATION_IMPL_178_VALUE, SOURCE_LOCATION_IMPL_1797_VALUE, SOURCE_LOCATION_IMPL_18_VALUE,
    SOURCE_LOCATION_IMPL_1914_VALUE, SOURCE_LOCATION_IMPL_329_VALUE, SOURCE_LOCATION_IMPL_361_VALUE,
    SOURCE_LOCATION_IMPL_468_VALUE, SOURCE_LOCATION_IMPL_62_VALUE, SOURCE_LOCATION_IMPL_898_VALUE,
    SOURCE_LOCATION_IMPL_99_VALUE,
};
use crate::src::codegen::code_stub_assembler::{
    AllocationFlag, CodeStubArguments, CodeStubAssembler, IndexAdvanceMode, SlackTrackingMode,
};
use crate::src::codegen::define_code_stub_assembler_macros::bind_2;
use crate::src::codegen::interface_descriptors::{
    ArrayIncludesHoleyDoublesDescriptorParameterIndices_20, CallTrampolineDescriptorParameterIndices,
};
use crate::src::codegen::tnode::{
    Int32T, IntPtrT, IntegralT, MACHINE_REPRESENTATION_OF_VALUE_2, MACHINE_REPRESENTATION_OF_VALUE_3,
    PHI_MACHINE_REPRESENTATION_OF_OBJECT, TNode, Word32T, WordT,
};
use crate::src::common::globals::{BranchHint, GotoHint, int31_t};
use crate::src::common::message_template::MessageTemplate;
use crate::src::compiler::code_assembler::{
    CheckBounds, CodeAssembler, CodeAssemblerCheckedNode, CodeAssemblerLabel, CodeAssemblerLabelType,
    CodeAssemblerState, ScopedExceptionHandler, TypedCodeAssemblerVariable, cast_2, cast_4,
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
use crate::src::objects::union::{JSAny, MaybeObject, Union, UnionHeapObject};
use crate::src::roots::roots::RootIndex;
use crate::src::runtime::runtime::FunctionId;
use crate::src::wasm::wasm_objects::WasmStruct;
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShadowRealmBuiltinsAssembler {
    pub base: CodeStubAssembler,
}

impl ShadowRealmBuiltinsAssembler {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

pub type ImportValueFulfilledFunctionContextSlot = u32;
impl ShadowRealmBuiltinsAssembler {
    pub const EVAL_CONTEXT_SLOT: ImportValueFulfilledFunctionContextSlot = ContextField::MIN_CONTEXT_SLOTS as u32;
    pub const SPECIFIER_SLOT: ImportValueFulfilledFunctionContextSlot = Self::EVAL_CONTEXT_SLOT + 1;
    pub const EXPORT_NAME_SLOT: ImportValueFulfilledFunctionContextSlot = Self::SPECIFIER_SLOT + 1;
    pub const CONTEXT_LENGTH: ImportValueFulfilledFunctionContextSlot = Self::EXPORT_NAME_SLOT + 1;

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    pub unsafe fn allocate_js_wrapped_function(
        this: *mut Self,
        context: TNode<Context>,
        target: TNode<Object>,
    ) -> TNode<JSObject> {
        let native_context = CodeStubAssembler::load_native_context(this as *mut CodeStubAssembler, context);
        let map = <CodeAssemblerCheckedNode<Object, true>>::to_map_t_node(&mut CodeAssembler::cast_t_node::<Object>(
            &raw mut (*this).base.base_code_assembler,
            TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_3(
                &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                TNode::<Context>::from_t_node_native_context(native_context),
                ContextField::WRAPPED_FUNCTION_MAP_INDEX as i32,
            ),
            rt::EMPTY.as_ptr(),
        ));
        let wrapped = CodeStubAssembler::allocate_js_object_from_map(
            this as *mut CodeStubAssembler,
            map,
            optional::<TNode<HeapObject>>::from_nullopt_t(NULLOPT),
            optional::<TNode<FixedArray>>::from_nullopt_t(NULLOPT),
            <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
            SlackTrackingMode::NoSlackTracking,
        );
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<Object, { MACHINE_REPRESENTATION_OF_VALUE_3 as u8 }>(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_js_object(wrapped),
            offset_of!(JSWrappedFunction, wrapped_target_function) as i32,
            target,
        );
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<
            Context,
            { MACHINE_REPRESENTATION_OF_VALUE_2 as u8 },
        >(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_js_object(wrapped),
            offset_of!(JSWrappedFunction, context) as i32,
            context,
        );
        wrapped
    }

    pub unsafe fn create_import_value_fulfilled_function_context(
        this: *mut Self,
        caller_context: TNode<NativeContext>,
        eval_context: TNode<NativeContext>,
        specifier: TNode<String>,
        export_name: TNode<String>,
    ) -> TNode<Context> {
        let context = TorqueGeneratedExportedMacrosAssembler::AllocateSyntheticFunctionContext(
            &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
            caller_context,
            int31_t::new(Self::CONTEXT_LENGTH as i32),
        );
        CodeStubAssembler::store_context_element_no_write_barrier(
            this as *mut CodeStubAssembler,
            context,
            Self::EVAL_CONTEXT_SLOT as i32,
            TNode::<Object>::from_t_node_native_context(eval_context),
        );
        CodeStubAssembler::store_context_element_no_write_barrier(
            this as *mut CodeStubAssembler,
            context,
            Self::SPECIFIER_SLOT as i32,
            TNode::<Object>::from_t_node_string(specifier),
        );
        CodeStubAssembler::store_context_element_no_write_barrier(
            this as *mut CodeStubAssembler,
            context,
            Self::EXPORT_NAME_SLOT as i32,
            TNode::<Object>::from_t_node_string(export_name),
        );
        context
    }

    pub unsafe fn allocate_import_value_fulfilled_function(
        this: *mut Self,
        caller_context: TNode<NativeContext>,
        eval_context: TNode<NativeContext>,
        specifier: TNode<String>,
        export_name: TNode<String>,
    ) -> TNode<JSFunction> {
        let function_context = Self::create_import_value_fulfilled_function_context(
            this,
            caller_context,
            eval_context,
            specifier,
            export_name,
        );
        CodeStubAssembler::allocate_root_function_with_context_root_index(
            this as *mut CodeStubAssembler,
            RootIndex::ShadowRealmImportValueFulfilledSharedFun,
            function_context,
            optional::<TNode<NativeContext>>::new(),
        )
    }

    pub unsafe fn check_accessor(
        this: *mut Self,
        array: TNode<DescriptorArray>,
        index: TNode<IntPtrT>,
        name: TNode<Name>,
        bailout: *mut CodeAssemblerLabel,
    ) {
        let key = CodeStubAssembler::load_key_by_descriptor_entry(this as *mut CodeStubAssembler, array, index);
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                this as *mut CodeStubAssembler,
                TNode::<UnionHeapObject>::from_t_node_name(key),
                TNode::<UnionHeapObject>::from_t_node_name(name),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_329_VALUE.p() }),
            )),
            bailout,
            GotoHint::None,
        );
        let value = CodeStubAssembler::load_value_by_descriptor_entry(this as *mut CodeStubAssembler, array, index);
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(TorqueGeneratedExportedMacrosAssembler::IsAccessorInfo(
                &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                cast_2!(this, value),
            )),
            bailout,
            GotoHint::None,
        );
    }

    pub unsafe fn shadow_realm_throw(
        this: *mut Self,
        context: TNode<Context>,
        fallback_message: MessageTemplate,
        exception: TNode<Object>,
    ) {
        let template_index =
            CodeAssembler::smi_constant_i32(&raw mut (*this).base.base_code_assembler, fallback_message as i32);
        CodeAssembler::call_runtime_function_id_2::<Smi, Object>(
            &raw mut (*this).base.base_code_assembler,
            FunctionId::ShadowRealmThrow,
            TNode::<Object>::from_t_node_context(context),
            template_index,
            exception,
        );
        CodeAssembler::unreachable(&raw mut (*this).base.base_code_assembler);
    }
}

impl Generate {
    /// https://tc39.es/proposal-shadowrealm/#sec-getwrappedvalue
    pub unsafe fn ShadowRealmGetWrappedValue(state: *mut CodeAssemblerState) {
        // https://tc39.es/proposal-shadowrealm/#sec-getwrappedvalue
        rt::object!(assembler = ShadowRealmGetWrappedValueAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ShadowRealmGetWrappedValue".as_ptr(),
            c"../../src/builtins/builtins-shadow-realm-gen.cc".as_ptr(),
            110,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::ShadowRealmGetWrappedValue);
        ShadowRealmGetWrappedValueAssembler::generate_shadow_realm_get_wrapped_value_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShadowRealmGetWrappedValueAssembler {
    pub base: ShadowRealmBuiltinsAssembler,
}

impl ShadowRealmGetWrappedValueAssembler {
    pub unsafe fn generate_shadow_realm_get_wrapped_value_impl(this: *mut Self) {
        let context = Self::parameter::<Context>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_20::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1714_VALUE.p() }),
        );
        let creation_context = Self::parameter::<Context>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_20::CreationContext,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1914_VALUE.p() }),
        );
        let target_context = Self::parameter::<Context>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_20::TargetContext,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1032_VALUE.p() }),
        );
        let value = Self::parameter::<Object>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_20::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1089_VALUE.p() }),
        );
        rt::object!(
            if_primitive = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_callable = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            unwrap = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            wrap = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            slow_wrap = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        rt::object!(
            bailout = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        // 2. Return value.
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                &raw mut (*this).base.base,
                TNode::<MaybeObject>::from_t_node_object(value),
            )),
            if_primitive,
            GotoHint::None,
        );
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::js_any_is_not_primitive(
                &raw mut (*this).base.base,
                cast_4!(this, value),
            )),
            if_primitive,
            GotoHint::None,
        );
        // 1. If Type(value) is Object, then
        // 1a. If IsCallable(value) is false, throw a TypeError exception.
        // 1b. Return ? WrappedFunctionCreate(callerRealm, value).
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_callable(
                &raw mut (*this).base.base,
                cast_4!(this, value),
            )),
            if_callable,
            bailout,
            BranchHint::None,
        );
        bind_2!(this, if_primitive);
        CodeAssembler::return_(&raw mut (*this).base.base.base_code_assembler, value);
        bind_2!(this, if_callable);
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            target = TypedCodeAssemblerVariable::<Object>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 }>(
                &raw mut (*this).base.base.base_code_assembler
            )
        );
        TypedCodeAssemblerVariable::<Object>::assign(target, value);
        // WrappedFunctionCreate
        // https://tc39.es/proposal-shadowrealm/#sec-wrappedfunctioncreate
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_js_wrapped_function(
                &raw mut (*this).base.base,
                cast_4!(this, value),
            )),
            unwrap,
            wrap,
            BranchHint::None,
        );
        bind_2!(this, unwrap);
        // The intermediate wrapped functions are not user-visible. And calling a
        // wrapped function won't cause a side effect in the creation realm.
        // Unwrap here to avoid nested unwrapping at the call site.
        let target_wrapped_function =
            <CodeAssemblerCheckedNode<Object, true>>::to_js_wrapped_function_t_node(&mut CodeAssembler::cast_t_node::<
                Object,
            >(
                &raw mut (*this).base.base.base_code_assembler,
                value,
                rt::EMPTY.as_ptr(),
            ));
        TypedCodeAssemblerVariable::<Object>::assign(
            target,
            CodeStubAssembler::load_object_field(
                &raw mut (*this).base.base,
                TNode::<HeapObject>::from_t_node_js_wrapped_function(target_wrapped_function),
                offset_of!(JSWrappedFunction, wrapped_target_function) as i32,
            ),
        );
        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, wrap);
        bind_2!(this, wrap);
        // Disallow wrapping of slow-mode functions. We need to figure out
        // whether the length and name property are in the original state.
        let map = CodeStubAssembler::load_map(
            &raw mut (*this).base.base,
            cast_4!(this, TypedCodeAssemblerVariable::<Object>::value(target)),
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_dictionary_map(&raw mut (*this).base.base, map)),
            slow_wrap,
            GotoHint::None,
        );
        // Check whether the length and name properties are still present as
        // AccessorInfo objects. If so, their value can be recomputed even if
        // the actual value on the object changes.
        let bit_field3 = CodeStubAssembler::load_map_bit_field3(&raw mut (*this).base.base, map);
        let number_of_own_descriptors = CodeAssembler::signed_word_t(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<WordT>::from_t_node_uint_ptr_t(CodeStubAssembler::decode_word_from_word32::<
                i32,
                10,
                10,
                u32,
                { BIT_FIELD_SHIFT_10 },
                { <BitField<i32, 10, 10>>::MASK_I32 },
            >(
                &raw mut (*this).base.base,
                TNode::<Word32T>::from_t_node_uint32_t(bit_field3),
            )),
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::int_ptr_less_than(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<WordT>::from_t_node_int_ptr_t(number_of_own_descriptors),
                TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                    &raw mut (*this).base.base.base_code_assembler,
                    JSFunction::MIN_DESCRIPTORS_FOR_FAST_BIND_AND_WRAP as isize,
                )),
            )),
            slow_wrap,
            GotoHint::None,
        );
        // We don't need to check the exact accessor here because the only case
        // custom accessor arise is with function templates via API, and in that
        // case the object is in dictionary mode

        let descriptors =
            <CodeAssemblerCheckedNode<Union<DescriptorArray, WasmStruct>, true>>::to_descriptor_array_t_node(
                &mut CodeAssembler::cast_t_node::<Union<DescriptorArray, WasmStruct>>(
                    &raw mut (*this).base.base.base_code_assembler,
                    TorqueGeneratedExportedMacrosAssembler::LoadMapInstanceDescriptors(
                        &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
                        map,
                    ),
                    rt::EMPTY.as_ptr(),
                ),
            );
        ShadowRealmBuiltinsAssembler::check_accessor(
            this as *mut ShadowRealmBuiltinsAssembler,
            descriptors,
            CodeAssembler::int_ptr_constant(
                &raw mut (*this).base.base.base_code_assembler,
                JSFunctionOrBoundFunctionOrWrappedFunction::LENGTH_DESCRIPTOR_INDEX as isize,
            ),
            TNode::<Name>::from_t_node_internalized_string_read_only(CodeStubAssembler::length_string_constant(
                &raw mut (*this).base.base,
            )),
            slow_wrap,
        );
        ShadowRealmBuiltinsAssembler::check_accessor(
            this as *mut ShadowRealmBuiltinsAssembler,
            descriptors,
            CodeAssembler::int_ptr_constant(
                &raw mut (*this).base.base.base_code_assembler,
                JSFunctionOrBoundFunctionOrWrappedFunction::NAME_DESCRIPTOR_INDEX as isize,
            ),
            TNode::<Name>::from_t_node_internalized_string_read_only(CodeStubAssembler::name_string_constant(
                &raw mut (*this).base.base,
            )),
            slow_wrap,
        );
        // Verify that prototype matches the function prototype of the target
        // context.
        let prototype = TNode::<Object>::from_t_node_js_prototype(CodeStubAssembler::load_map_prototype(
            &raw mut (*this).base.base,
            map,
        ));
        let function_map = TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_3(
            &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
            target_context,
            ContextField::WRAPPED_FUNCTION_MAP_INDEX as i32,
        );
        let function_prototype = TNode::<Object>::from_t_node_js_prototype(CodeStubAssembler::load_map_prototype(
            &raw mut (*this).base.base,
            <CodeAssemblerCheckedNode<Object, true>>::to_map_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base.base_code_assembler,
                function_map,
                rt::EMPTY.as_ptr(),
            )),
        ));
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_not_equal(
                &raw mut (*this).base.base,
                TNode::<UnionHeapObject>::from_t_node_object(prototype),
                TNode::<UnionHeapObject>::from_t_node_object(function_prototype),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_178_VALUE.p() }),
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
        let wrapped = ShadowRealmBuiltinsAssembler::allocate_js_wrapped_function(
            this as *mut ShadowRealmBuiltinsAssembler,
            creation_context,
            TypedCodeAssemblerVariable::<Object>::value(target),
        );
        // 9. Return wrapped.
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_js_object(wrapped),
        );
        bind_2!(this, slow_wrap);
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            CodeAssembler::call_runtime_function_id_2::<Context, Object>(
                &raw mut (*this).base.base.base_code_assembler,
                FunctionId::ShadowRealmWrappedFunctionCreate,
                TNode::<Object>::from_t_node_context(context),
                creation_context,
                TypedCodeAssemblerVariable::<Object>::value(target),
            ),
        );
        bind_2!(this, bailout);
        CodeStubAssembler::throw_type_error_object(
            &raw mut (*this).base.base,
            context,
            MessageTemplate::NotCallable,
            optional::<TNode<Object>>::from_v_ref(value),
            optional::<TNode<Object>>::from_nullopt_t(NULLOPT),
            optional::<TNode<Object>>::from_nullopt_t(NULLOPT),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ShadowRealmBuiltinsAssembler::destroy(this as *mut ShadowRealmBuiltinsAssembler);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_20,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        // https://tc39.es/proposal-shadowrealm/#sec-getwrappedvalue
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        ShadowRealmBuiltinsAssembler::construct(this as *mut ShadowRealmBuiltinsAssembler, state);
        // https://tc39.es/proposal-shadowrealm/#sec-getwrappedvalue
    }
}

impl rt::Destroy for ShadowRealmGetWrappedValueAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ShadowRealmGetWrappedValueAssembler) {
        ShadowRealmGetWrappedValueAssembler::destroy(this)
    }
}

impl Generate {
    /// https://tc39.es/proposal-shadowrealm/#sec-wrapped-function-exotic-objects-call-thisargument-argumentslist
    pub unsafe fn CallWrappedFunction(state: *mut CodeAssemblerState) {
        // https://tc39.es/proposal-shadowrealm/#sec-wrapped-function-exotic-objects-call-thisargument-argumentslist
        rt::object!(assembler = CallWrappedFunctionAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"CallWrappedFunction".as_ptr(),
            c"../../src/builtins/builtins-shadow-realm-gen.cc".as_ptr(),
            220,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::CallWrappedFunction);
        CallWrappedFunctionAssembler::generate_call_wrapped_function_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallWrappedFunctionAssembler {
    pub base: ShadowRealmBuiltinsAssembler,
}

impl CallWrappedFunctionAssembler {
    pub unsafe fn generate_call_wrapped_function_impl(this: *mut Self) {
        let argc = Self::unchecked_parameter(this, CallTrampolineDescriptorParameterIndices::ActualArgumentsCount);
        let argc_ptr = CodeAssembler::change_int32_to_int_ptr(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Word32T>::from_t_node_int32_t(argc),
        );
        let wrapped_function = Self::parameter::<JSWrappedFunction>(
            this,
            CallTrampolineDescriptorParameterIndices::Function,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1097_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            CallTrampolineDescriptorParameterIndices::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_99_VALUE.p() }),
        );
        CodeStubAssembler::perform_stack_check(&raw mut (*this).base.base, context);
        rt::object!(
            call_exception = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        rt::object!(
            target_not_callable = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        // 1. Let target be F.[[WrappedTargetFunction]].
        let target =
            <CodeAssemblerCheckedNode<Object, true>>::to_js_receiver_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base.base_code_assembler,
                CodeStubAssembler::load_object_field(
                    &raw mut (*this).base.base,
                    TNode::<HeapObject>::from_t_node_js_wrapped_function(wrapped_function),
                    offset_of!(JSWrappedFunction, wrapped_target_function) as i32,
                ),
                rt::EMPTY.as_ptr(),
            ));
        // 2. Assert: IsCallable(target) is true.
        // 4. Let callerRealm be ? GetFunctionRealm(F).
        let mut caller_context = CodeStubAssembler::load_object_field_as_context(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::from_t_node_js_wrapped_function(wrapped_function),
            offset_of!(JSWrappedFunction, context) as i32,
        );
        // 3. Let targetRealm be ? GetFunctionRealm(target).
        let mut target_context = TNode::<Context>::from_t_node_native_context(CodeStubAssembler::get_function_realm(
            &raw mut (*this).base.base,
            caller_context,
            target,
            target_not_callable,
        ));
        // 5. NOTE: Any exception objects produced after this point are associated
        // with callerRealm.

        rt::local!(args = CodeStubArguments::construct(&raw mut (*this).base.base, argc_ptr));
        let receiver = TNode::<Object>::from_t_node_js_any(CodeStubArguments::get_receiver(args));
        // 6. Let wrappedArgs be a new empty List.
        let mut wrapped_args =
            <CodeAssemblerCheckedNode<FixedArrayBase, true>>::to_fixed_array_t_node(&mut CodeAssembler::cast_t_node::<
                FixedArrayBase,
            >(
                &raw mut (*this).base.base.base_code_assembler,
                CodeStubAssembler::allocate_fixed_array_int_ptr_t(
                    &raw mut (*this).base.base,
                    ElementsKind::PACKED_ELEMENTS,
                    argc_ptr,
                    <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
                    optional::<TNode<Map>>::from_nullopt_t(NULLOPT),
                ),
                rt::EMPTY.as_ptr(),
            ));
        // Fill the fixed array so that heap verifier doesn't complain about it.
        CodeStubAssembler::fill_fixed_array_with_value(
            &raw mut (*this).base.base,
            ElementsKind::PACKED_ELEMENTS,
            wrapped_args,
            CodeAssembler::int_ptr_constant(&raw mut (*this).base.base.base_code_assembler, 0),
            argc_ptr,
            RootIndex::UndefinedValue,
        );
        // 8. Let wrappedThisArgument to ? GetWrappedValue(targetRealm, thisArgument).
        // Create wrapped value in the target realm.
        let wrapped_receiver = CodeAssembler::call_builtin_t_node_object::<Context, Context, Object, Object>(
            &raw mut (*this).base.base.base_code_assembler,
            builtin::ShadowRealmGetWrappedValue,
            TNode::<Object>::from_t_node_context(caller_context),
            target_context,
            caller_context,
            receiver,
        );
        CodeStubAssembler::store_fixed_array_element_object(
            &raw mut (*this).base.base,
            wrapped_args,
            0,
            wrapped_receiver,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            CheckBounds::Always,
        );
        // 7. For each element arg of argumentsList, do
        {
            rt::temp!(t, function<*const __policy_storage, *mut TNode<IntPtrT>>);
            CodeStubAssembler::build_fast_loop(
                &raw mut (*this).base.base,
                CodeAssembler::int_ptr_constant(&raw mut (*this).base.base.base_code_assembler, 0),
                CodeStubArguments::get_length_without_receiver(args),
                {
                    function::<*const __policy_storage, *mut TNode<IntPtrT>>::construct::<
                        GenerateCallWrappedFunctionImplClosure,
                    >(
                        t.p(),
                        GenerateCallWrappedFunctionImplClosure {
                            this_: this,
                            caller_context: &raw mut caller_context,
                            target_context: &raw mut target_context,
                            args,
                            wrapped_args: &raw mut wrapped_args,
                        },
                    );
                    t.live()
                },
                1,
                CodeStubAssembler::NO_LOOP_UNROLLING,
                IndexAdvanceMode::Post,
            );
        }
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_exception = TypedCodeAssemblerVariable::<Object>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(&raw mut (*this).base.base.base_code_assembler)
        );
        let result: TNode<Object> = {
            rt::object!(
                handler = ScopedExceptionHandler::construct_code_assembler_label(
                    &raw mut (*this).base.base.base_code_assembler,
                    call_exception,
                    var_exception
                )
            );
            let args_count = CodeAssembler::int32_constant(&raw mut (*this).base.base.base_code_assembler, 0); // args already on the stack
            // 9. Let result be the Completion Record of Call(target,
            // wrappedThisArgument, wrappedArgs).
            CodeAssembler::call_builtin_t_node_builtin::<JSReceiver, Int32T, Int32T, FixedArray, Object>(
                &raw mut (*this).base.base.base_code_assembler,
                builtin::CallVarargs,
                TNode::<Object>::from_t_node_context(target_context),
                target,
                args_count,
                argc,
                wrapped_args,
            )
        };
        // 10. If result.[[Type]] is normal or result.[[Type]] is return, then
        // 10a. Return ? GetWrappedValue(callerRealm, result.[[Value]]).
        let wrapped_result = CodeAssembler::call_builtin_t_node_object::<Context, Context, Object, JSAny>(
            &raw mut (*this).base.base.base_code_assembler,
            builtin::ShadowRealmGetWrappedValue,
            TNode::<Object>::from_t_node_context(caller_context),
            caller_context,
            target_context,
            result,
        );
        CodeStubArguments::pop_and_return(args, wrapped_result);
        // 11. Else,
        bind_2!(this, call_exception);
        // 11a. Throw a TypeError exception.
        ShadowRealmBuiltinsAssembler::shadow_realm_throw(
            this as *mut ShadowRealmBuiltinsAssembler,
            context,
            MessageTemplate::CallWrappedFunctionThrew,
            TypedCodeAssemblerVariable::<Object>::value(var_exception),
        );
        bind_2!(this, target_not_callable);
        // A wrapped value should not be non-callable.
        CodeAssembler::unreachable(&raw mut (*this).base.base.base_code_assembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ShadowRealmBuiltinsAssembler::destroy(this as *mut ShadowRealmBuiltinsAssembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateCallWrappedFunctionImplClosure {
    pub this_: *mut CallWrappedFunctionAssembler,
    pub caller_context: *mut TNode<Context>,
    pub target_context: *mut TNode<Context>,
    pub args: *mut CodeStubArguments,
    pub wrapped_args: *mut TNode<FixedArray>,
}

impl GenerateCallWrappedFunctionImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, index: TNode<IntPtrT>) {
        // 7a. Let wrappedValue be ? GetWrappedValue(targetRealm, arg).
        // Create wrapped value in the target realm.
        let wrapped_value = CodeAssembler::call_builtin_t_node_object::<Context, Context, JSAny, Object>(
            &raw mut (*(*this).this_).base.base.base_code_assembler,
            builtin::ShadowRealmGetWrappedValue,
            TNode::<Object>::from_t_node_context(*(*this).caller_context),
            *(*this).target_context,
            *(*this).caller_context,
            CodeStubArguments::at_index((*this).args, index),
        );
        // 7b. Append wrappedValue to wrappedArgs.
        CodeStubAssembler::store_fixed_array_element_t_node_object::<IntPtrT>(
            &raw mut (*(*this).this_).base.base,
            *(*this).wrapped_args,
            CodeAssembler::int_ptr_add(
                &raw mut (*(*this).this_).base.base.base_code_assembler,
                index,
                CodeAssembler::int_ptr_constant(&raw mut (*(*this).this_).base.base.base_code_assembler, 1),
            ),
            wrapped_value,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            0,
            CheckBounds::Always,
        );
    }
}

impl CallWrappedFunctionAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        ShadowRealmBuiltinsAssembler::construct(this as *mut ShadowRealmBuiltinsAssembler, state);
        // https://tc39.es/proposal-shadowrealm/#sec-wrapped-function-exotic-objects-call-thisargument-argumentslist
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
        // https://tc39.es/proposal-shadowrealm/#sec-wrapped-function-exotic-objects-call-thisargument-argumentslist
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: CallTrampolineDescriptorParameterIndices,
    ) -> TNode<Int32T> {
        // https://tc39.es/proposal-shadowrealm/#sec-wrapped-function-exotic-objects-call-thisargument-argumentslist
        CodeAssembler::unchecked_parameter::<Int32T>(&raw mut (*this).base.base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for CallWrappedFunctionAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallWrappedFunctionAssembler) { CallWrappedFunctionAssembler::destroy(this) }
}

rt::forward!(GenerateCallWrappedFunctionImplClosure as CallWithArgs<TNode<IntPtrT>, ()>: call(this: *const Self, index: TNode<IntPtrT>) = Self::call);

impl Generate {
    /// https://tc39.es/proposal-shadowrealm/#sec-shadowrealm.prototype.importvalue
    pub unsafe fn ShadowRealmPrototypeImportValue(state: *mut CodeAssemblerState) {
        // https://tc39.es/proposal-shadowrealm/#sec-shadowrealm.prototype.importvalue
        rt::object!(assembler = ShadowRealmPrototypeImportValueAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ShadowRealmPrototypeImportValue".as_ptr(),
            c"../../src/builtins/builtins-shadow-realm-gen.cc".as_ptr(),
            310,
        );
        CodeStubAssembler::emit_builtin_prolog(
            &raw mut (*assembler).base.base,
            builtin::ShadowRealmPrototypeImportValue,
        );
        ShadowRealmPrototypeImportValueAssembler::generate_shadow_realm_prototype_import_value_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShadowRealmPrototypeImportValueAssembler {
    pub base: ShadowRealmBuiltinsAssembler,
}

impl ShadowRealmPrototypeImportValueAssembler {
    pub unsafe fn generate_shadow_realm_prototype_import_value_impl(this: *mut Self) {
        let method_name: *const i8 = c"ShadowRealm.prototype.importValue".as_ptr();
        let context = Self::parameter::<Context>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_15::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1797_VALUE.p() }),
        );
        // 1. Let O be this value.
        let o = Self::parameter::<Object>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_15::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_468_VALUE.p() }),
        );
        // 2. Perform ? ValidateShadowRealmObject(O).
        CodeStubAssembler::throw_if_not_instance_type(
            &raw mut (*this).base.base,
            context,
            o,
            instance_types::JS_SHADOW_REALM_TYPE,
            method_name,
        );
        // 3. Let specifierString be ? ToString(specifier).
        let specifier = Self::parameter::<Object>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_15::Specifier,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_62_VALUE.p() }),
        );
        let specifier_string = CodeStubAssembler::to_string_inline(&raw mut (*this).base.base, context, specifier);
        // 4. Let exportNameString be ? ToString(exportName).
        let export_name = Self::parameter::<Object>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_15::ExportName,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1096_VALUE.p() }),
        );
        let export_name_string = CodeStubAssembler::to_string_inline(&raw mut (*this).base.base, context, export_name);
        // 5. Let callerRealm be the current Realm Record.
        let caller_context = CodeStubAssembler::load_native_context(&raw mut (*this).base.base, context);
        // 6. Let evalRealm be O.[[ShadowRealm]].
        // 7. Let evalContext be O.[[ExecutionContext]].
        let eval_context = <CodeAssemblerCheckedNode<Object, true>>::to_native_context_t_node(
            &mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base.base_code_assembler,
                CodeStubAssembler::load_object_field(
                    &raw mut (*this).base.base,
                    cast_4!(this, o),
                    offset_of!(JSShadowRealm, native_context) as i32,
                ),
                rt::EMPTY.as_ptr(),
            ),
        );
        // 8. Return ? ShadowRealmImportValue(specifierString, exportNameString,
        // callerRealm, evalRealm, evalContext).
        let result = ShadowRealmBuiltinsAssembler::import_value(
            this as *mut ShadowRealmBuiltinsAssembler,
            caller_context,
            eval_context,
            specifier_string,
            export_name_string,
        );
        CodeAssembler::return_(&raw mut (*this).base.base.base_code_assembler, result);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ShadowRealmBuiltinsAssembler::destroy(this as *mut ShadowRealmBuiltinsAssembler);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_15,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        // https://tc39.es/proposal-shadowrealm/#sec-shadowrealm.prototype.importvalue
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        ShadowRealmBuiltinsAssembler::construct(this as *mut ShadowRealmBuiltinsAssembler, state);
        // https://tc39.es/proposal-shadowrealm/#sec-shadowrealm.prototype.importvalue
    }
}

impl rt::Destroy for ShadowRealmPrototypeImportValueAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ShadowRealmPrototypeImportValueAssembler) {
        ShadowRealmPrototypeImportValueAssembler::destroy(this)
    }
}

impl ShadowRealmBuiltinsAssembler {
    /// https://tc39.es/proposal-shadowrealm/#sec-shadowrealmimportvalue
    pub unsafe fn import_value(
        this: *mut Self,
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
        let inner_capability = CodeAssembler::call_runtime_object_function_id::<String, Object>(
            &raw mut (*this).base.base_code_assembler,
            FunctionId::ShadowRealmImportValue,
            TNode::<Object>::from_t_node_native_context(eval_context),
            specifier,
        );
        // 9. Let steps be the steps of an ExportGetter function as described below.
        // 10. Let onFulfilled be ! CreateBuiltinFunction(steps, 1, "", «
        // [[ExportNameString]] », callerRealm).
        // 11. Set onFulfilled.[[ExportNameString]] to exportNameString.
        let on_fulfilled =
            Self::allocate_import_value_fulfilled_function(this, caller_context, eval_context, specifier, export_name);
        let on_rejected =
            <CodeAssemblerCheckedNode<Object, true>>::to_js_function_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base_code_assembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_3(
                    &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                    TNode::<Context>::from_t_node_native_context(caller_context),
                    ContextField::SHADOW_REALM_IMPORT_VALUE_REJECTED_INDEX as i32,
                ),
                rt::EMPTY.as_ptr(),
            ));
        // 12. Let promiseCapability be ! NewPromiseCapability(%Promise%).
        let promise = TorqueGeneratedExportedMacrosAssembler::NewJSPromise_2(
            &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
            TNode::<Context>::from_t_node_native_context(caller_context),
        );
        // 13. Return ! PerformPromiseThen(innerCapability.[[Promise]], onFulfilled,
        // callerRealm.[[Intrinsics]].[[%ThrowTypeError%]], promiseCapability).
        CodeAssembler::call_builtin_t_node_builtin::<Object, JSFunction, JSFunction, JSPromise, Object>(
            &raw mut (*this).base.base_code_assembler,
            builtin::PerformPromiseThen,
            TNode::<Object>::from_t_node_native_context(caller_context),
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
        rt::object!(assembler = ShadowRealmImportValueFulfilledAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ShadowRealmImportValueFulfilled".as_ptr(),
            c"../../src/builtins/builtins-shadow-realm-gen.cc".as_ptr(),
            375,
        );
        CodeStubAssembler::emit_builtin_prolog(
            &raw mut (*assembler).base.base,
            builtin::ShadowRealmImportValueFulfilled,
        );
        ShadowRealmImportValueFulfilledAssembler::generate_shadow_realm_import_value_fulfilled_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShadowRealmImportValueFulfilledAssembler {
    pub base: ShadowRealmBuiltinsAssembler,
}

impl ShadowRealmImportValueFulfilledAssembler {
    pub unsafe fn generate_shadow_realm_import_value_fulfilled_impl(this: *mut Self) {
        // An ExportGetter function is an anonymous built-in function with a
        // [[ExportNameString]] internal slot. When an ExportGetter function is called
        // with argument exports, it performs the following steps:
        // 8. Let realm be f.[[Realm]].
        let context = Self::parameter::<Context>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_60::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_361_VALUE.p() }),
        );
        let eval_context =
            <CodeAssemblerCheckedNode<Object, true>>::to_context_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base.base_code_assembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_3(
                    &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
                    context,
                    ShadowRealmBuiltinsAssembler::EVAL_CONTEXT_SLOT as i32,
                ),
                rt::EMPTY.as_ptr(),
            ));
        rt::object!(
            get_export_exception = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        // 2. Let f be the active function object.
        // 3. Let string be f.[[ExportNameString]].
        // 4. Assert: Type(string) is String.
        let export_name_string =
            <CodeAssemblerCheckedNode<Object, true>>::to_string_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base.base_code_assembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_3(
                    &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
                    context,
                    ShadowRealmBuiltinsAssembler::EXPORT_NAME_SLOT as i32,
                ),
                rt::EMPTY.as_ptr(),
            ));
        let exports_arg = Self::parameter::<JSAny>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_60::Exports,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_898_VALUE.p() }),
        );
        // 1. Assert: exports is a module namespace exotic object.
        // Spec issue: https://github.com/tc39/proposal-shadowrealm/issues/424
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(TorqueGeneratedExportedMacrosAssembler::IsJSModuleNamespace(
                &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
                TNode::<Object>::from_t_node_js_any(exports_arg),
            )),
            get_export_exception,
            GotoHint::None,
        );
        let exports =
            <CodeAssemblerCheckedNode<JSAny, true>>::to_js_module_namespace_t_node(&mut CodeAssembler::cast_t_node::<
                JSAny,
            >(
                &raw mut (*this).base.base.base_code_assembler,
                exports_arg,
                rt::EMPTY.as_ptr(),
            ));
        // 5. Let hasOwn be ? HasOwnProperty(exports, string).
        // 6. If hasOwn is false, throw a TypeError exception.
        // 7. Let value be ? Get(exports, string).

        // The only exceptions thrown by Runtime::GetModuleNamespaceExport are
        // either the export is not found or the module is not initialized.
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_exception = TypedCodeAssemblerVariable::<Object>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(&raw mut (*this).base.base.base_code_assembler)
        );
        let value: TNode<Object> = {
            rt::object!(
                handler = ScopedExceptionHandler::construct_code_assembler_label(
                    &raw mut (*this).base.base.base_code_assembler,
                    get_export_exception,
                    var_exception
                )
            );
            CodeAssembler::call_runtime_function_id::<JSModuleNamespace, String, Object>(
                &raw mut (*this).base.base.base_code_assembler,
                FunctionId::GetModuleNamespaceExport,
                TNode::<Object>::from_t_node_context(eval_context),
                exports,
                export_name_string,
            )
        };
        // 9. Return ? GetWrappedValue(realm, value).
        let caller_context = CodeStubAssembler::load_native_context(&raw mut (*this).base.base, context);
        let wrapped_result = CodeAssembler::call_builtin_t_node_object::<NativeContext, Context, Object, Object>(
            &raw mut (*this).base.base.base_code_assembler,
            builtin::ShadowRealmGetWrappedValue,
            TNode::<Object>::from_t_node_native_context(caller_context),
            caller_context,
            eval_context,
            value,
        );
        CodeAssembler::return_(&raw mut (*this).base.base.base_code_assembler, wrapped_result);
        bind_2!(this, get_export_exception);
        let specifier_string =
            <CodeAssemblerCheckedNode<Object, true>>::to_string_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base.base_code_assembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_3(
                    &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
                    context,
                    ShadowRealmBuiltinsAssembler::SPECIFIER_SLOT as i32,
                ),
                rt::EMPTY.as_ptr(),
            ));
        CodeStubAssembler::throw_type_error_object(
            &raw mut (*this).base.base,
            context,
            MessageTemplate::UnresolvableExport,
            optional::<TNode<Object>>::from_v_3::<TNode<String>, String>(specifier_string),
            optional::<TNode<Object>>::from_v_3::<TNode<String>, String>(export_name_string),
            optional::<TNode<Object>>::from_nullopt_t(NULLOPT),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ShadowRealmBuiltinsAssembler::destroy(this as *mut ShadowRealmBuiltinsAssembler);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_60,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        // ExportGetter of
        // https://tc39.es/proposal-shadowrealm/#sec-shadowrealmimportvalue
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        ShadowRealmBuiltinsAssembler::construct(this as *mut ShadowRealmBuiltinsAssembler, state);
        // ExportGetter of
        // https://tc39.es/proposal-shadowrealm/#sec-shadowrealmimportvalue
    }
}

impl rt::Destroy for ShadowRealmImportValueFulfilledAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ShadowRealmImportValueFulfilledAssembler) {
        ShadowRealmImportValueFulfilledAssembler::destroy(this)
    }
}

impl Generate {
    pub unsafe fn ShadowRealmImportValueRejected(state: *mut CodeAssemblerState) {
        rt::object!(assembler = ShadowRealmImportValueRejectedAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ShadowRealmImportValueRejected".as_ptr(),
            c"../../src/builtins/builtins-shadow-realm-gen.cc".as_ptr(),
            429,
        );
        CodeStubAssembler::emit_builtin_prolog(
            &raw mut (*assembler).base.base,
            builtin::ShadowRealmImportValueRejected,
        );
        ShadowRealmImportValueRejectedAssembler::generate_shadow_realm_import_value_rejected_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShadowRealmImportValueRejectedAssembler {
    pub base: ShadowRealmBuiltinsAssembler,
}

impl ShadowRealmImportValueRejectedAssembler {
    pub unsafe fn generate_shadow_realm_import_value_rejected_impl(this: *mut Self) {
        let context = Self::parameter::<Context>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_61::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_18_VALUE.p() }),
        );
        let exception = Self::parameter::<Object>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_61::Exception,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1461_VALUE.p() }),
        );
        ShadowRealmBuiltinsAssembler::shadow_realm_throw(
            this as *mut ShadowRealmBuiltinsAssembler,
            context,
            MessageTemplate::ImportShadowRealmRejected,
            exception,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ShadowRealmBuiltinsAssembler::destroy(this as *mut ShadowRealmBuiltinsAssembler);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_61,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        ShadowRealmBuiltinsAssembler::construct(this as *mut ShadowRealmBuiltinsAssembler, state);
    }
}

impl rt::Destroy for ShadowRealmImportValueRejectedAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ShadowRealmImportValueRejectedAssembler) {
        ShadowRealmImportValueRejectedAssembler::destroy(this)
    }
}
