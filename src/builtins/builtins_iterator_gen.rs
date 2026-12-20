// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-iterator-gen.cc, src/builtins/builtins-iterator-gen.h

use crate::builtin_definitions::builtin;
use crate::gen_::torque_generated::csa_types::TorqueStructIteratorRecord;
use crate::gen_::torque_generated::exported_macros_assembler::TorqueGeneratedExportedMacrosAssembler;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__functional::function::{__Cr_function_7c2b3, __Cr_function_fn_b4b16};
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::initializer_list::initializer_list;
use crate::lib::source_location::source_location;
use crate::src::builtins::builtins::Generate;
use crate::src::builtins::builtins_collections_gen::{
    BranchIfIterableWithOriginalKeyOrValueMapIterator, BranchIfIterableWithOriginalValueSetIterator,
};
use crate::src::builtins::builtins_string_gen::StringBuiltinsAssembler;
use crate::src::builtins::copies::lib::source_location::{
    __Cr_source_location___impl_value_00b19, __Cr_source_location___impl_value_03d88,
    __Cr_source_location___impl_value_06715, __Cr_source_location___impl_value_09705,
    __Cr_source_location___impl_value_0b186, __Cr_source_location___impl_value_0cac0,
    __Cr_source_location___impl_value_0d05f, __Cr_source_location___impl_value_128d0,
    __Cr_source_location___impl_value_14a5d, __Cr_source_location___impl_value_18090,
    __Cr_source_location___impl_value_23480, __Cr_source_location___impl_value_26a70,
    __Cr_source_location___impl_value_2e9e4, __Cr_source_location___impl_value_2eef3,
    __Cr_source_location___impl_value_35f68, __Cr_source_location___impl_value_3a88a78eb4618d1d,
    __Cr_source_location___impl_value_47c49, __Cr_source_location___impl_value_53137,
    __Cr_source_location___impl_value_588fe, __Cr_source_location___impl_value_5b1f8,
    __Cr_source_location___impl_value_62e02, __Cr_source_location___impl_value_6ccd7,
    __Cr_source_location___impl_value_7c335, __Cr_source_location___impl_value_82836,
    __Cr_source_location___impl_value_851c5, __Cr_source_location___impl_value_89419,
    __Cr_source_location___impl_value_8d807, __Cr_source_location___impl_value_a1dac,
    __Cr_source_location___impl_value_ab510, __Cr_source_location___impl_value_b8169,
    __Cr_source_location___impl_value_daffa, __Cr_source_location___impl_value_e3114,
    __Cr_source_location___impl_value_e409a, __Cr_source_location___impl_value_e8f11,
    __Cr_source_location___impl_value_f1b19, __Cr_source_location___impl_value_f3121,
    __Cr_source_location___impl_value_f6692, __Cr_source_location___impl_value_f9659,
    __Cr_source_location___impl_value_ffbc9,
};
use crate::src::builtins::copies::src::codegen::tnode::PhiMachineRepresentationOf_JSArray;
use crate::src::builtins::growable_fixed_array_gen::GrowableFixedArray;
use crate::src::codegen::code_stub_assembler::CodeStubAssembler;
use crate::src::codegen::interface_descriptors::{
    ForOfNextLoadDoneLazyDeoptContinuationDescriptor,
    ForOfNextLoadDoneLazyDeoptContinuationDescriptor_ParameterIndices,
    ForOfNextLoadValueEagerDeoptContinuationDescriptor,
    ForOfNextLoadValueEagerDeoptContinuationDescriptor_ParameterIndices,
    ForOfNextLoadValueLazyDeoptContinuationDescriptor,
    ForOfNextLoadValueLazyDeoptContinuationDescriptor_ParameterIndices, ForOfNextResultDeoptContinuationDescriptor,
    ForOfNextResultDeoptContinuationDescriptor_ParameterIndices, GetIteratorStackParameterDescriptor,
    GetIteratorStackParameterDescriptor_ParameterIndices, IterableToFixedArrayDescriptor,
    IterableToFixedArrayDescriptor_ParameterIndices, IterableToFixedArrayForWasmDescriptor,
    IterableToFixedArrayForWasmDescriptor_ParameterIndices, IterableToFixedArrayWithSymbolLookupSlowDescriptor,
    IterableToFixedArrayWithSymbolLookupSlowDescriptor_ParameterIndices, IterableToListConvertHolesDescriptor,
    IterableToListConvertHolesDescriptor_ParameterIndices, IterableToListDescriptor,
    IterableToListDescriptor_ParameterIndices, IterableToListMayPreserveHolesDescriptor,
    IterableToListMayPreserveHolesDescriptor_ParameterIndices, IterableToListWithSymbolLookupDescriptor,
    IterableToListWithSymbolLookupDescriptor_ParameterIndices, SingleParameterOnStackDescriptor,
    SingleParameterOnStackDescriptor_ParameterIndices, StringListFromIterableDescriptor,
    StringListFromIterableDescriptor_ParameterIndices,
};
use crate::src::codegen::tnode::{
    BoolT, Int32T, IntPtrT, IntegralT, PhiMachineRepresentationOf_JSAny, PhiMachineRepresentationOf_Object, TNode,
    TNode_Union_TheHole_JSMessageObject, Uint16T, Uint32T, Word32T, WordT,
};
use crate::src::common::globals::{branch_hint, goto_hint};
use crate::src::common::message_template::message_template;
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerLabel, CodeAssemblerState, CodeAssemblerVariable, CodeAssembler_CheckedNode,
    ScopedExceptionHandler, TypedCodeAssemblerVariable,
};
use crate::src::handles::handles::Handle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::contexts::Context;
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::hole::TheHole;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_objects::{JSIteratorResult, JSMessageObject, JSReceiver};
use crate::src::objects::map::Map;
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::InternalizedString;
use crate::src::objects::tagged::ReadOnly;
use crate::src::objects::union::{JSAny, JSAnyNotSmi, MaybeObject, Union_Smi_Object_aab6, internal_Union_e13b5};
use crate::src::runtime::runtime::Runtime;

impl IteratorBuiltinsAssembler {
    /// Returns object[Symbol.iterator].
    pub unsafe fn GetIteratorMethod(this: *mut Self, context: TNode<Context>, object: TNode<JSAny>) -> TNode<JSAny> {
        CodeStubAssembler::GetProperty(
            this as *mut CodeStubAssembler,
            context,
            object,
            Handle::<Name>::new_T_172::<Symbol>(FactoryBase::<Factory>::internal_iterator_symbol_b0d00(
                CodeAssembler::factory(&raw const (*this).base.base_CodeAssembler) as *mut FactoryBase<Factory>,
            )),
        )
    }

    /// https://tc39.es/ecma262/#sec-getiterator --- never used for
    /// @@asyncIterator.
    pub unsafe fn GetIterator(
        this: *mut Self,
        context: TNode<Context>,
        object: TNode<JSAny>,
    ) -> TorqueStructIteratorRecord {
        let method = TNode::<Object>::new_T::<JSAny>(Self::GetIteratorMethod(this, context, object));
        Self::GetIterator_TNode_Object(this, context, object, method)
    }

    pub unsafe fn GetIterator_TNode_Object(
        this: *mut Self,
        context: TNode<Context>,
        object: TNode<JSAny>,
        method: TNode<Object>,
    ) -> TorqueStructIteratorRecord {
        rt::local!(if_not_callable, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_not_callable,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _if_not_callable = rt::guard(if_not_callable);
        rt::local!(if_callable, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_callable,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_callable = rt::guard(if_callable);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                this as *mut CodeStubAssembler,
                TNode::<MaybeObject>::new_T::<Object>(method),
            )),
            if_not_callable,
            goto_hint::kNone,
        );
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsCallable(
                this as *mut CodeStubAssembler,
                <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<Object>(
                    &raw mut (*this).base.base_CodeAssembler,
                    method,
                    rt::EMPTY.as_ptr(),
                )),
            )),
            if_callable,
            if_not_callable,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_not_callable);
        CodeAssembler::CallRuntime_FunctionId_TNode_Object_T_1410::<JSAny, Object>(
            &raw mut (*this).base.base_CodeAssembler,
            Runtime::kThrowIteratorError,
            TNode::<Object>::new_T::<Context>(context),
            object,
        );
        CodeAssembler::Unreachable(&raw mut (*this).base.base_CodeAssembler);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_callable);
        {
            let iterator = CodeStubAssembler::Call_Object(this as *mut CodeStubAssembler, context, method, object);
            rt::local!(get_next, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                get_next,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _get_next = rt::guard(get_next);
            rt::local!(if_notobject, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_notobject,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kDeferred,
            );
            let _if_notobject = rt::guard(if_notobject);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                    this as *mut CodeStubAssembler,
                    TNode::<MaybeObject>::new_T::<JSAny>(iterator),
                )),
                if_notobject,
                goto_hint::kNone,
            );
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::JSAnyIsNotPrimitive(
                    this as *mut CodeStubAssembler,
                    <CodeAssembler_CheckedNode<JSAny, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<JSAny>(
                        &raw mut (*this).base.base_CodeAssembler,
                        iterator,
                        rt::EMPTY.as_ptr(),
                    )),
                )),
                get_next,
                if_notobject,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_notobject);
            CodeAssembler::CallRuntime::<Object>(
                &raw mut (*this).base.base_CodeAssembler,
                Runtime::kThrowSymbolIteratorInvalid,
                TNode::<Object>::new_T::<Context>(context),
            );
            CodeAssembler::Unreachable(&raw mut (*this).base.base_CodeAssembler);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, get_next);
            let next = CodeStubAssembler::GetProperty(
                this as *mut CodeStubAssembler,
                context,
                iterator,
                Handle::<Name>::new_T_172::<InternalizedString>(FactoryBase::<Factory>::internal_next_string_57aa9(
                    CodeAssembler::factory(&raw const (*this).base.base_CodeAssembler) as *mut FactoryBase<Factory>,
                )),
            );
            TorqueStructIteratorRecord { object: TNode::<JSReceiver>::UncheckedCast(iterator.to_Node_ptr()), next }
        }
    }

    /// https://tc39.es/ecma262/#sec-iteratorstep
    /// If the iterator is done, goto {if_done}, otherwise returns an iterator
    /// result.
    /// `fast_iterator_result_map` refers to the map for the JSIteratorResult
    /// object, loaded from the native context.
    pub unsafe fn IteratorStep(
        this: *mut Self,
        context: TNode<Context>,
        iterator: *const TorqueStructIteratorRecord,
        if_done: *mut CodeAssemblerLabel,
        fast_iterator_result_map: __Cr_optional_15d95<TNode<Map>>,
    ) -> TNode<JSReceiver> {
        // IteratorStep is used at the top of iterator loops, so check for stack
        // overflow and process pending interrupts here.
        CodeStubAssembler::PerformStackCheck(this as *mut CodeStubAssembler, context);
        // 1. a. Let result be ? Invoke(iterator, "next", « »).
        let result = CodeStubAssembler::Call_JSAny(
            this as *mut CodeStubAssembler,
            context,
            (*iterator).next,
            (*iterator).object,
        );
        // 3. If Type(result) is not Object, throw a TypeError exception.
        rt::local!(if_notobject, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_notobject, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _if_notobject = rt::guard(if_notobject);
        rt::local!(return_result, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            return_result,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _return_result = rt::guard(return_result);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                this as *mut CodeStubAssembler,
                TNode::<MaybeObject>::new_T::<JSAny>(result),
            )),
            if_notobject,
            goto_hint::kNone,
        );
        let heap_object_result = <CodeAssembler_CheckedNode<JSAny, true>>::to_TNode_JSAnyNotSmi(
            &mut CodeAssembler::Cast_T::<JSAny>(&raw mut (*this).base.base_CodeAssembler, result, rt::EMPTY.as_ptr()),
        );
        let result_map = CodeStubAssembler::LoadMap(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::new_T::<JSAnyNotSmi>(heap_object_result),
        );
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::JSAnyIsNotPrimitiveMap(
                this as *mut CodeStubAssembler,
                result_map,
            )),
            if_notobject,
            goto_hint::kNone,
        );
        // IteratorComplete
        // 2. Return ToBoolean(? Get(iterResult, "done")).
        Self::IteratorComplete(this, context, heap_object_result, if_done, fast_iterator_result_map);
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, return_result);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_notobject);
        CodeAssembler::CallRuntime_FunctionId_TNode_Object_T_1410::<JSAny, Object>(
            &raw mut (*this).base.base_CodeAssembler,
            Runtime::kThrowIteratorResultNotAnObject,
            TNode::<Object>::new_T::<Context>(context),
            result,
        );
        CodeAssembler::Unreachable(&raw mut (*this).base.base_CodeAssembler);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, return_result);
        <CodeAssembler_CheckedNode<JSAnyNotSmi, true>>::to_TNode_JSReceiver(&mut CodeAssembler::Cast_T::<JSAnyNotSmi>(
            &raw mut (*this).base.base_CodeAssembler,
            heap_object_result,
            rt::EMPTY.as_ptr(),
        ))
    }

    /// https://tc39.es/ecma262/#sec-iteratorcomplete
    pub unsafe fn IteratorComplete(
        this: *mut Self,
        context: TNode<Context>,
        iterator: TNode<JSAnyNotSmi>,
        if_done: *mut CodeAssemblerLabel,
        mut fast_iterator_result_map: __Cr_optional_15d95<TNode<Map>>,
    ) {
        rt::local!(return_result, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            return_result,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _return_result = rt::guard(return_result);
        let result_map = CodeStubAssembler::LoadMap(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::new_T::<JSAnyNotSmi>(iterator),
        );
        if fast_iterator_result_map.__Cr_to_bool_const_b2e93() {
            // Fast iterator result case:
            rt::local!(if_generic, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_generic,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_generic = rt::guard(if_generic);
            // 4. Return result.
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                    this as *mut CodeStubAssembler,
                    TNode::<Union_Smi_Object_aab6>::new_T::<Map>(result_map),
                    TNode::<Union_Smi_Object_aab6>::new_T::<Map>(
                        *__Cr_optional_15d95::<TNode<Map>>::__Cr_op_deref_67575(&raw mut fast_iterator_result_map),
                    ),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_0d05f.p() }),
                )),
                if_generic,
                goto_hint::kNone,
            );
            // 2. Return ToBoolean(? Get(iterResult, "done")).
            let done = CodeStubAssembler::LoadObjectField(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::new_T::<JSAnyNotSmi>(iterator),
                JSIteratorResult::kDoneOffset as i32,
            );
            CodeStubAssembler::BranchIfToBooleanIsTrue(this as *mut CodeStubAssembler, done, if_done, return_result);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_generic);
        }
        // Generic iterator result case:
        // 2. Return ToBoolean(? Get(iterResult, "done")).
        let done = CodeStubAssembler::GetProperty(
            this as *mut CodeStubAssembler,
            context,
            TNode::<JSAny>::new_T::<JSAnyNotSmi>(iterator),
            Handle::<Name>::new_T_172::<InternalizedString>(FactoryBase::<Factory>::internal_done_string_15b91(
                CodeAssembler::factory(&raw const (*this).base.base_CodeAssembler) as *mut FactoryBase<Factory>,
            )),
        );
        CodeStubAssembler::BranchIfToBooleanIsTrue(
            this as *mut CodeStubAssembler,
            TNode::<Object>::new_T::<JSAny>(done),
            if_done,
            return_result,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, return_result);
    }

    /// https://tc39.es/ecma262/#sec-iteratorvalue
    /// Return the `value` field from an iterator.
    /// `fast_iterator_result_map` refers to the map for the JSIteratorResult
    /// object, loaded from the native context.
    pub unsafe fn IteratorValue(
        this: *mut Self,
        context: TNode<Context>,
        result: TNode<JSReceiver>,
        mut fast_iterator_result_map: __Cr_optional_15d95<TNode<Map>>,
    ) -> TNode<JSAny> {
        rt::local!(exit, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(exit, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _exit = rt::guard(exit);
        rt::local!(var_value, TypedCodeAssemblerVariable<JSAny>);
        TypedCodeAssemblerVariable::<JSAny>::ctor::<{ PhiMachineRepresentationOf_JSAny }>(
            var_value,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_value = rt::guard(var_value);
        if fast_iterator_result_map.__Cr_to_bool_const_b2e93() {
            // Fast iterator result case:
            rt::local!(if_generic, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_generic,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_generic = rt::guard(if_generic);
            let map = CodeStubAssembler::LoadMap(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::new_T::<JSReceiver>(result),
            );
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                    this as *mut CodeStubAssembler,
                    TNode::<Union_Smi_Object_aab6>::new_T::<Map>(map),
                    TNode::<Union_Smi_Object_aab6>::new_T::<Map>(
                        *__Cr_optional_15d95::<TNode<Map>>::__Cr_op_deref_67575(&raw mut fast_iterator_result_map),
                    ),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_06715.p() }),
                )),
                if_generic,
                goto_hint::kNone,
            );
            TypedCodeAssemblerVariable::<JSAny>::op_assign(
                var_value,
                <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSAny(&mut CodeAssembler::Cast_T::<Object>(
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeStubAssembler::LoadObjectField(
                        this as *mut CodeStubAssembler,
                        TNode::<HeapObject>::new_T::<JSReceiver>(result),
                        JSIteratorResult::kValueOffset as i32,
                    ),
                    rt::EMPTY.as_ptr(),
                )),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, exit);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_generic);
        }
        // Generic iterator result case:
        TypedCodeAssemblerVariable::<JSAny>::op_assign(
            var_value,
            CodeStubAssembler::GetProperty(
                this as *mut CodeStubAssembler,
                context,
                TNode::<JSAny>::new_T::<JSReceiver>(result),
                Handle::<Name>::new_T_172::<InternalizedString>(FactoryBase::<Factory>::internal_value_string_cbbd6(
                    CodeAssembler::factory(&raw const (*this).base.base_CodeAssembler) as *mut FactoryBase<Factory>,
                )),
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, exit);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, exit);
        TypedCodeAssemblerVariable::<JSAny>::value(var_value)
    }

    pub unsafe fn Iterate(
        this: *mut Self,
        context: TNode<Context>,
        iterable: TNode<JSAny>,
        func: *mut __Cr_function_fn_b4b16,
        merged_variables: initializer_list<*mut CodeAssemblerVariable>,
    ) {
        Self::internal_Iterate_TNode_Context_TNode_JSAny_TNode_Object_function_0d890(
            this,
            context,
            iterable,
            TNode::<Object>::new_T::<JSAny>(Self::GetIteratorMethod(this, context, iterable)),
            &mut rt::scoped(__Cr_function_fn_b4b16::__Cr_new_function_fn_ref_9558b(func)).0,
            merged_variables,
        );
    }

    pub unsafe fn internal_Iterate_TNode_Context_TNode_JSAny_TNode_Object_function_0d890(
        this: *mut Self,
        context: TNode<Context>,
        iterable: TNode<JSAny>,
        iterable_fn: TNode<Object>,
        func: *mut __Cr_function_fn_b4b16,
        merged_variables: initializer_list<*mut CodeAssemblerVariable>,
    ) {
        {
            rt::temp!(t_1, __Cr_function_7c2b3<TNode<BoolT>>);
            rt::temp!(t_2, __Cr_function_fn_b4b16);
            __Cr_function_7c2b3::<TNode<BoolT>>::__Cr_ctor_Lambda_void_Lambda_647_3cc97(
                t_1.p(),
                IteratorBuiltinsAssembler_Iterate_Lambda { this_: this },
            );
            Self::internal_Iterate_TNode_Context_TNode_JSAny_TNode_Object_function_82eb6(
                this,
                context,
                iterable,
                iterable_fn,
                t_1.live(),
                {
                    *t_2.p() = __Cr_function_fn_b4b16::__Cr_new_function_fn_ref_9558b(func);
                    t_2.live()
                },
                merged_variables,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratorBuiltinsAssembler_Iterate_Lambda {
    pub this_: *mut IteratorBuiltinsAssembler,
}

impl IteratorBuiltinsAssembler_Iterate_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<BoolT> {
        CodeAssembler::Int32TrueConstant(&raw mut (*(*this).this_).base.base_CodeAssembler)
    }
}

impl IteratorBuiltinsAssembler {
    pub unsafe fn internal_Iterate_TNode_Context_TNode_JSAny_TNode_Object_function_82eb6(
        this: *mut Self,
        context: TNode<Context>,
        iterable: TNode<JSAny>,
        iterable_fn: TNode<Object>,
        condition: *mut __Cr_function_7c2b3<TNode<BoolT>>,
        func: *mut __Cr_function_fn_b4b16,
        merged_variables: initializer_list<*mut CodeAssemblerVariable>,
    ) {
        rt::local!(done, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(done, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _done = rt::guard(done);
        rt::local!(early_break, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            early_break,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _early_break = rt::guard(early_break);
        let iterator_record = Self::GetIterator_TNode_Object(this, context, iterable, iterable_fn);
        rt::local!(if_exception, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_exception, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _if_exception = rt::guard(if_exception);
        rt::local!(var_exception, TypedCodeAssemblerVariable<Object>);
        TypedCodeAssemblerVariable::<Object>::ctor::<{ PhiMachineRepresentationOf_Object }>(
            var_exception,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_exception = rt::guard(var_exception);
        rt::local!(loop_start, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_initializer_list_CodeAssemblerVariable_ptr(
            loop_start,
            &raw mut (*this).base.base_CodeAssembler,
            merged_variables,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _loop_start = rt::guard(loop_start);
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, loop_start);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, loop_start);
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(__Cr_function_7c2b3::<TNode<BoolT>>::call(condition)),
            early_break,
            goto_hint::kNone,
        );
        let next = Self::IteratorStep(
            this,
            context,
            &raw const iterator_record,
            done,
            __Cr_optional_15d95::<TNode<Map>>::__Cr_new_nullopt_t_7c9c5(nullopt),
        );
        let next_value = TNode::<Object>::new_T::<JSAny>(Self::IteratorValue(
            this,
            context,
            next,
            __Cr_optional_15d95::<TNode<Map>>::__Cr_new_nullopt_t_7c9c5(nullopt),
        ));
        {
            rt::local!(handler, ScopedExceptionHandler);
            ScopedExceptionHandler::ctor_CodeAssemblerLabel_ptr(
                handler,
                &raw mut (*this).base.base_CodeAssembler,
                if_exception,
                var_exception,
            );
            let _handler = rt::guard(handler);
            __Cr_function_fn_b4b16::__Cr_call_T_const_031c3(func, next_value);
        }
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, loop_start);
        if CodeAssemblerLabel::is_used(early_break) {
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, early_break);
            TorqueGeneratedExportedMacrosAssembler::IteratorClose(
                &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                context,
                iterator_record,
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, done);
        }
        if CodeAssemblerLabel::is_used(if_exception) {
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_exception);
            let message = TNode::<HeapObject>::new_T::<internal_Union_e13b5<TheHole, JSMessageObject>>(
                CodeStubAssembler::GetPendingMessage(this as *mut CodeStubAssembler),
            );
            CodeStubAssembler::SetPendingMessage(
                this as *mut CodeStubAssembler,
                TNode_Union_TheHole_JSMessageObject::new_T::<ReadOnly<TheHole>>(CodeStubAssembler::TheHoleConstant(
                    this as *mut CodeStubAssembler,
                )),
            );
            TorqueGeneratedExportedMacrosAssembler::IteratorCloseOnException(
                &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                context,
                iterator_record.object,
            );
            CodeAssembler::CallRuntime_FunctionId_TNode_Object_TNode_Object_T_1410::<HeapObject>(
                &raw mut (*this).base.base_CodeAssembler,
                Runtime::kReThrowWithMessage,
                TNode::<Object>::new_T::<Context>(context),
                TypedCodeAssemblerVariable::<Object>::value(var_exception),
                message,
            );
            CodeAssembler::Unreachable(&raw mut (*this).base.base_CodeAssembler);
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, done);
    }

    /// https://tc39.es/ecma262/#sec-iterabletolist
    /// Build a JSArray by iterating over {iterable} using {iterator_fn},
    /// following the ECMAscript operation with the same name.
    pub unsafe fn IterableToList(
        this: *mut Self,
        context: TNode<Context>,
        iterable: TNode<JSAny>,
        iterator_fn: TNode<Object>,
    ) -> TNode<JSArray> {
        rt::local!(values, GrowableFixedArray);
        GrowableFixedArray::ctor(values, CodeAssembler::state(&raw mut (*this).base.base_CodeAssembler));
        let _values = rt::guard(values);
        Self::FillFixedArrayFromIterable(this, context, iterable, iterator_fn, values);
        GrowableFixedArray::ToJSArray(values, context)
    }

    pub unsafe fn IterableToFixedArray(
        this: *mut Self,
        context: TNode<Context>,
        iterable: TNode<JSAny>,
        iterator_fn: TNode<Object>,
    ) -> TNode<FixedArray> {
        rt::local!(values, GrowableFixedArray);
        GrowableFixedArray::ctor(values, CodeAssembler::state(&raw mut (*this).base.base_CodeAssembler));
        let _values = rt::guard(values);
        Self::FillFixedArrayFromIterable(this, context, iterable, iterator_fn, values);
        let new_array = GrowableFixedArray::ToFixedArray(values);
        new_array
    }

    pub unsafe fn FillFixedArrayFromIterable(
        this: *mut Self,
        context: TNode<Context>,
        iterable: TNode<JSAny>,
        iterator_fn: TNode<Object>,
        mut values: *mut GrowableFixedArray,
    ) {
        // 1. Let iteratorRecord be ? GetIterator(items, method) (handled by Iterate).

        // 2. Let values be a new empty List.

        // The GrowableFixedArray has already been created. It's ok if we do this step
        // out of order, since creating an empty List is not observable.

        // 3. Let next be true. (handled by Iterate)
        // 4. Repeat, while next is not false (handled by Iterate)
        {
            rt::temp!(t_1, __Cr_function_fn_b4b16);
            __Cr_function_fn_b4b16::__Cr_ctor_Lambda_void_Lambda_647_67c2f(
                t_1.p(),
                IteratorBuiltinsAssembler_FillFixedArrayFromIterable_Lambda { values: &raw mut values },
            );
            Self::internal_Iterate_TNode_Context_TNode_JSAny_TNode_Object_function_0d890(
                this,
                context,
                iterable,
                iterator_fn,
                t_1.live(),
                initializer_list::<*mut CodeAssemblerVariable> {
                    __begin_: &[
                        GrowableFixedArray::var_array(values) as *mut CodeAssemblerVariable,
                        GrowableFixedArray::var_capacity(values) as *mut CodeAssemblerVariable,
                        GrowableFixedArray::var_length(values) as *mut CodeAssemblerVariable,
                    ] as *const [*mut CodeAssemblerVariable; 3]
                        as *const *mut CodeAssemblerVariable,
                    __size_: 3,
                },
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratorBuiltinsAssembler_FillFixedArrayFromIterable_Lambda {
    pub values: *mut *mut GrowableFixedArray,
}

impl IteratorBuiltinsAssembler_FillFixedArrayFromIterable_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, value: TNode<Object>) {
        // Handled by Iterate:
        //  a. Set next to ? IteratorStep(iteratorRecord).
        //  b. If next is not false, then
        //   i. Let nextValue be ? IteratorValue(next).

        //   ii. Append nextValue to the end of the List values.
        GrowableFixedArray::Push(*(*this).values, value);
    }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-iterabletolist
    pub unsafe fn IterableToList(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-iterabletolist
        rt::local!(assembler, IterableToListAssembler);
        IterableToListAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"IterableToList".as_ptr(),
            c"../../src/builtins/builtins-iterator-gen.cc".as_ptr(),
            265,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base, builtin::IterableToList);
        IterableToListAssembler::GenerateIterableToListImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IterableToListAssembler {
    pub base: IteratorBuiltinsAssembler,
}

impl rt::Destroy for IterableToListAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut IterableToListAssembler) { IterableToListAssembler::dtor(this) }
}

impl IterableToListAssembler {
    pub unsafe fn GenerateIterableToListImpl(this: *mut Self) {
        let context = Self::Parameter_Context(
            this,
            IterableToListDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_8d807.p() }),
        );
        let iterable = Self::Parameter_JSAny(
            this,
            IterableToListDescriptor::kIterable,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_e3114.p() }),
        );
        let iterator_fn = Self::Parameter_Object(
            this,
            IterableToListDescriptor::kIteratorFn,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_e409a.p() }),
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<JSArray>(IteratorBuiltinsAssembler::IterableToList(
                this as *mut IteratorBuiltinsAssembler,
                context,
                iterable,
                iterator_fn,
            )),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        IteratorBuiltinsAssembler::ctor(this as *mut IteratorBuiltinsAssembler, state);
        // https://tc39.es/ecma262/#sec-iterabletolist
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: IterableToListDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        // https://tc39.es/ecma262/#sec-iterabletolist
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: IterableToListDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        // https://tc39.es/ecma262/#sec-iterabletolist
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSAny(
        this: *mut Self,
        index: IterableToListDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<JSAny> {
        // https://tc39.es/ecma262/#sec-iterabletolist
        CodeAssembler::Parameter_JSAny(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { IteratorBuiltinsAssembler::dtor(this as *mut IteratorBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn IterableToFixedArray(state: *mut CodeAssemblerState) {
        rt::local!(assembler, IterableToFixedArrayAssembler);
        IterableToFixedArrayAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"IterableToFixedArray".as_ptr(),
            c"../../src/builtins/builtins-iterator-gen.cc".as_ptr(),
            273,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base, builtin::IterableToFixedArray);
        IterableToFixedArrayAssembler::GenerateIterableToFixedArrayImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IterableToFixedArrayAssembler {
    pub base: IteratorBuiltinsAssembler,
}

impl rt::Destroy for IterableToFixedArrayAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut IterableToFixedArrayAssembler) { IterableToFixedArrayAssembler::dtor(this) }
}

impl IterableToFixedArrayAssembler {
    pub unsafe fn GenerateIterableToFixedArrayImpl(this: *mut Self) {
        let context = Self::Parameter_Context(
            this,
            IterableToFixedArrayDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f3121.p() }),
        );
        let iterable = Self::Parameter_JSAny(
            this,
            IterableToFixedArrayDescriptor::kIterable,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_2eef3.p() }),
        );
        let iterator_fn = Self::Parameter_Object(
            this,
            IterableToFixedArrayDescriptor::kIteratorFn,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_128d0.p() }),
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<FixedArray>(IteratorBuiltinsAssembler::IterableToFixedArray(
                this as *mut IteratorBuiltinsAssembler,
                context,
                iterable,
                iterator_fn,
            )),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        IteratorBuiltinsAssembler::ctor(this as *mut IteratorBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: IterableToFixedArrayDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: IterableToFixedArrayDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSAny(
        this: *mut Self,
        index: IterableToFixedArrayDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<JSAny> {
        CodeAssembler::Parameter_JSAny(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { IteratorBuiltinsAssembler::dtor(this as *mut IteratorBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn IterableToFixedArrayForWasm(state: *mut CodeAssemblerState) {
        rt::local!(assembler, IterableToFixedArrayForWasmAssembler);
        IterableToFixedArrayForWasmAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"IterableToFixedArrayForWasm".as_ptr(),
            c"../../src/builtins/builtins-iterator-gen.cc".as_ptr(),
            282,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base, builtin::IterableToFixedArrayForWasm);
        IterableToFixedArrayForWasmAssembler::GenerateIterableToFixedArrayForWasmImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IterableToFixedArrayForWasmAssembler {
    pub base: IteratorBuiltinsAssembler,
}

impl rt::Destroy for IterableToFixedArrayForWasmAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut IterableToFixedArrayForWasmAssembler) {
        IterableToFixedArrayForWasmAssembler::dtor(this)
    }
}

impl IterableToFixedArrayForWasmAssembler {
    pub unsafe fn GenerateIterableToFixedArrayForWasmImpl(this: *mut Self) {
        let context = Self::Parameter_Context(
            this,
            IterableToFixedArrayForWasmDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_03d88.p() }),
        );
        let iterable = Self::Parameter_JSAny(
            this,
            IterableToFixedArrayForWasmDescriptor::kIterable,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_14a5d.p() }),
        );
        let expected_length = Self::Parameter_Smi(
            this,
            IterableToFixedArrayForWasmDescriptor::kExpectedLength,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_daffa.p() }),
        );
        let iterator_fn = TNode::<Object>::new_T::<JSAny>(IteratorBuiltinsAssembler::GetIteratorMethod(
            this as *mut IteratorBuiltinsAssembler,
            context,
            iterable,
        ));
        rt::local!(values, GrowableFixedArray);
        GrowableFixedArray::ctor(values, CodeAssembler::state(&raw mut (*this).base.base.base_CodeAssembler));
        let _values = rt::guard(values);
        rt::local!(done, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(done, &raw mut (*this).base.base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _done = rt::guard(done);
        IteratorBuiltinsAssembler::FillFixedArrayFromIterable(
            this as *mut IteratorBuiltinsAssembler,
            context,
            iterable,
            iterator_fn,
            values,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::WordEqual(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<WordT>::new_T::<IntPtrT>(CodeStubAssembler::PositiveSmiUntag(
                    &raw mut (*this).base.base,
                    expected_length,
                )),
                TNode::<WordT>::new_T::<IntPtrT>(TypedCodeAssemblerVariable::<IntPtrT>::value(
                    GrowableFixedArray::var_length(values),
                )),
            )),
            done,
            goto_hint::kNone,
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssembler::CallRuntime_FunctionId_TNode_Object_T_1410::<Smi, Object>(
                &raw mut (*this).base.base.base_CodeAssembler,
                Runtime::kThrowTypeError,
                TNode::<Object>::new_T::<Context>(context),
                CodeAssembler::compiler_SmiConstant_T_668_8c835(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    message_template::kWasmTrapMultiReturnLengthMismatch,
                ),
            ),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, done);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<FixedArray>(TypedCodeAssemblerVariable::<FixedArray>::value(
                GrowableFixedArray::var_array(values),
            )),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        IteratorBuiltinsAssembler::ctor(this as *mut IteratorBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: IterableToFixedArrayForWasmDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Smi(
        this: *mut Self,
        index: IterableToFixedArrayForWasmDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Smi> {
        CodeAssembler::Parameter_Smi(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSAny(
        this: *mut Self,
        index: IterableToFixedArrayForWasmDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<JSAny> {
        CodeAssembler::Parameter_JSAny(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { IteratorBuiltinsAssembler::dtor(this as *mut IteratorBuiltinsAssembler); }
}

impl IteratorBuiltinsAssembler {
    /// Currently at https://tc39.es/proposal-intl-list-format/
    /// https://tc39.es/ecma262/#sec-createstringlistfromiterable
    pub unsafe fn StringListFromIterable(
        this: *mut Self,
        mut context: TNode<Context>,
        iterable: TNode<JSAny>,
    ) -> TNode<FixedArray> {
        rt::local!(done, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(done, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _done = rt::guard(done);
        rt::local!(list, GrowableFixedArray);
        GrowableFixedArray::ctor(list, CodeAssembler::state(&raw mut (*this).base.base_CodeAssembler));
        let _list = rt::guard(list);
        // 1. If iterable is undefined, then
        //   a. Return a new empty List.
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsUndefined(
                this as *mut CodeStubAssembler,
                TNode::<Object>::new_T::<JSAny>(iterable),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_26a70.p() }),
            )),
            done,
            goto_hint::kNone,
        );
        // 2. Let iteratorRecord be ? GetIterator(items) (handled by Iterate).

        // 3. Let list be a new empty List.

        // 4. Let next be true (handled by Iterate).
        // 5. Repeat, while next is not false (handled by Iterate).
        {
            rt::temp!(t_1, __Cr_function_fn_b4b16);
            Self::Iterate(
                this,
                context,
                iterable,
                {
                    __Cr_function_fn_b4b16::__Cr_ctor_Lambda_void_Lambda_647_56b34(
                        t_1.p(),
                        IteratorBuiltinsAssembler_StringListFromIterable_Lambda {
                            this_: this,
                            list,
                            context: &raw mut context,
                        },
                    );
                    t_1.live()
                },
                initializer_list::<*mut CodeAssemblerVariable> {
                    __begin_: &[
                        GrowableFixedArray::var_array(list) as *mut CodeAssemblerVariable,
                        GrowableFixedArray::var_length(list) as *mut CodeAssemblerVariable,
                        GrowableFixedArray::var_capacity(list) as *mut CodeAssemblerVariable,
                    ] as *const [*mut CodeAssemblerVariable; 3]
                        as *const *mut CodeAssemblerVariable,
                    __size_: 3,
                },
            );
        }
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, done);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, done);
        // 6. Return list.
        GrowableFixedArray::ToFixedArray(list)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratorBuiltinsAssembler_StringListFromIterable_Lambda {
    pub this_: *mut IteratorBuiltinsAssembler,
    ///   iii. Append nextValue to the end of the List list.
    pub list: *mut GrowableFixedArray,
    pub context: *mut TNode<Context>,
}

impl IteratorBuiltinsAssembler_StringListFromIterable_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, next_value: TNode<Object>) {
        // Handled by Iterate:
        //  a. Set next to ? IteratorStep(iteratorRecord).
        //  b. If next is not false, then
        //   i. Let nextValue be ? IteratorValue(next).

        //   ii. If Type(nextValue) is not String, then
        rt::local!(if_isnotstringtype, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_isnotstringtype,
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _if_isnotstringtype = rt::guard(if_isnotstringtype);
        rt::local!(loop_body_end, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            loop_body_end,
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _loop_body_end = rt::guard(loop_body_end);
        CodeAssembler::GotoIf(
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                (*this).this_ as *mut CodeStubAssembler,
                TNode::<MaybeObject>::new_T::<Object>(next_value),
            )),
            if_isnotstringtype,
            goto_hint::kNone,
        );
        let next_value_type = CodeStubAssembler::LoadInstanceType(
            (*this).this_ as *mut CodeStubAssembler,
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*(*this).this_).base.base_CodeAssembler,
                next_value,
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::GotoIfNot(
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsStringInstanceType(
                (*this).this_ as *mut CodeStubAssembler,
                TNode::<Int32T>::new_T::<Uint16T>(next_value_type),
            )),
            if_isnotstringtype,
            goto_hint::kNone,
        );
        //   iii. Append nextValue to the end of the List list.
        GrowableFixedArray::Push((*this).list, next_value);
        CodeAssembler::Goto(&raw mut (*(*this).this_).base.base_CodeAssembler, loop_body_end);
        // 5.b.ii
        CodeStubAssembler::Bind((*this).this_ as *mut CodeStubAssembler, if_isnotstringtype);
        // 1. Let error be ThrowCompletion(a newly created TypeError object).

        CodeAssembler::CallRuntime_FunctionId_TNode_Object_T_TNode_Object_1410::<Smi, Object>(
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            Runtime::kThrowTypeError,
            TNode::<Object>::new_T::<Context>(*(*this).context),
            CodeAssembler::compiler_SmiConstant_T_668_8c835(
                &raw mut (*(*this).this_).base.base_CodeAssembler,
                message_template::kIterableYieldedNonString,
            ),
            next_value,
        );
        // 2. Return ? IteratorClose(iteratorRecord, error). (handled by
        // Iterate).
        CodeAssembler::Unreachable(&raw mut (*(*this).this_).base.base_CodeAssembler);
        CodeStubAssembler::Bind((*this).this_ as *mut CodeStubAssembler, loop_body_end);
    }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-createstringlistfromiterable
    pub unsafe fn StringListFromIterable(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-createstringlistfromiterable
        rt::local!(assembler, StringListFromIterableAssembler);
        StringListFromIterableAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"StringListFromIterable".as_ptr(),
            c"../../src/builtins/builtins-iterator-gen.cc".as_ptr(),
            363,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base, builtin::StringListFromIterable);
        StringListFromIterableAssembler::GenerateStringListFromIterableImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringListFromIterableAssembler {
    pub base: IteratorBuiltinsAssembler,
}

impl rt::Destroy for StringListFromIterableAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StringListFromIterableAssembler) { StringListFromIterableAssembler::dtor(this) }
}

impl StringListFromIterableAssembler {
    pub unsafe fn GenerateStringListFromIterableImpl(this: *mut Self) {
        let context = Self::Parameter_Context(
            this,
            StringListFromIterableDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b8169.p() }),
        );
        let iterable = Self::Parameter_JSAny(
            this,
            StringListFromIterableDescriptor::kIterable,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_18090.p() }),
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<FixedArray>(IteratorBuiltinsAssembler::StringListFromIterable(
                this as *mut IteratorBuiltinsAssembler,
                context,
                iterable,
            )),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: StringListFromIterableDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        // https://tc39.es/ecma262/#sec-createstringlistfromiterable
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSAny(
        this: *mut Self,
        index: StringListFromIterableDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<JSAny> {
        // https://tc39.es/ecma262/#sec-createstringlistfromiterable
        CodeAssembler::Parameter_JSAny(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        IteratorBuiltinsAssembler::ctor(this as *mut IteratorBuiltinsAssembler, state);
        // https://tc39.es/ecma262/#sec-createstringlistfromiterable
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { IteratorBuiltinsAssembler::dtor(this as *mut IteratorBuiltinsAssembler); }
}

impl Generate {
    /// This builtin always returns a new JSArray and is thus safe to use even in the
    /// presence of code that may call back into user-JS. This builtin will take the
    /// fast path if the iterable is a fast array and the Array prototype and the
    /// Symbol.iterator is untouched. The fast path skips the iterator and copies the
    /// backing store to the new array. Note that if the array has holes, the holes
    /// will be copied to the new array, which is inconsistent with the behavior of
    /// an actual iteration, where holes should be replaced with undefined (if the
    /// prototype has no elements). To maintain the correct behavior for holey
    /// arrays, use the builtins IterableToList or IterableToListWithSymbolLookup or
    /// IterableToListConvertHoles.
    pub unsafe fn IterableToListMayPreserveHoles(state: *mut CodeAssemblerState) {
        // This builtin always returns a new JSArray and is thus safe to use even in the
        // presence of code that may call back into user-JS. This builtin will take the
        // fast path if the iterable is a fast array and the Array prototype and the
        // Symbol.iterator is untouched. The fast path skips the iterator and copies the
        // backing store to the new array. Note that if the array has holes, the holes
        // will be copied to the new array, which is inconsistent with the behavior of
        // an actual iteration, where holes should be replaced with undefined (if the
        // prototype has no elements). To maintain the correct behavior for holey
        // arrays, use the builtins IterableToList or IterableToListWithSymbolLookup or
        // IterableToListConvertHoles.
        rt::local!(assembler, IterableToListMayPreserveHolesAssembler);
        IterableToListMayPreserveHolesAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"IterableToListMayPreserveHoles".as_ptr(),
            c"../../src/builtins/builtins-iterator-gen.cc".as_ptr(),
            380,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base, builtin::IterableToListMayPreserveHoles);
        IterableToListMayPreserveHolesAssembler::GenerateIterableToListMayPreserveHolesImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IterableToListMayPreserveHolesAssembler {
    pub base: IteratorBuiltinsAssembler,
}

impl rt::Destroy for IterableToListMayPreserveHolesAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut IterableToListMayPreserveHolesAssembler) {
        IterableToListMayPreserveHolesAssembler::dtor(this)
    }
}

impl IterableToListMayPreserveHolesAssembler {
    pub unsafe fn GenerateIterableToListMayPreserveHolesImpl(this: *mut Self) {
        let context = Self::Parameter_Context(
            this,
            IterableToListMayPreserveHolesDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a1dac.p() }),
        );
        let iterable = Self::Parameter_Object(
            this,
            IterableToListMayPreserveHolesDescriptor::kIterable,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ffbc9.p() }),
        );
        let iterator_fn = Self::Parameter_Object(
            this,
            IterableToListMayPreserveHolesDescriptor::kIteratorFn,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_82836.p() }),
        );
        rt::local!(slow_path, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            slow_path,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _slow_path = rt::guard(slow_path);
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(
                TorqueGeneratedExportedMacrosAssembler::IsFastJSArrayWithNoCustomIteration(
                    &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
                    context,
                    iterable,
                ),
            ),
            slow_path,
            goto_hint::kNone,
        );
        // The fast path will copy holes to the new array.
        CodeAssembler::TailCallBuiltin_Builtin_TNode_Object_T_1481::<Object>(
            &raw mut (*this).base.base.base_CodeAssembler,
            builtin::CloneFastJSArray,
            TNode::<Object>::new_T::<Context>(context),
            iterable,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, slow_path);
        CodeAssembler::TailCallBuiltin_Builtin_TNode_Object_T_T_1481::<Object, Object>(
            &raw mut (*this).base.base.base_CodeAssembler,
            builtin::IterableToList,
            TNode::<Object>::new_T::<Context>(context),
            iterable,
            iterator_fn,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        IteratorBuiltinsAssembler::ctor(this as *mut IteratorBuiltinsAssembler, state);
        // This builtin always returns a new JSArray and is thus safe to use even in the
        // presence of code that may call back into user-JS. This builtin will take the
        // fast path if the iterable is a fast array and the Array prototype and the
        // Symbol.iterator is untouched. The fast path skips the iterator and copies the
        // backing store to the new array. Note that if the array has holes, the holes
        // will be copied to the new array, which is inconsistent with the behavior of
        // an actual iteration, where holes should be replaced with undefined (if the
        // prototype has no elements). To maintain the correct behavior for holey
        // arrays, use the builtins IterableToList or IterableToListWithSymbolLookup or
        // IterableToListConvertHoles.
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: IterableToListMayPreserveHolesDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        // This builtin always returns a new JSArray and is thus safe to use even in the
        // presence of code that may call back into user-JS. This builtin will take the
        // fast path if the iterable is a fast array and the Array prototype and the
        // Symbol.iterator is untouched. The fast path skips the iterator and copies the
        // backing store to the new array. Note that if the array has holes, the holes
        // will be copied to the new array, which is inconsistent with the behavior of
        // an actual iteration, where holes should be replaced with undefined (if the
        // prototype has no elements). To maintain the correct behavior for holey
        // arrays, use the builtins IterableToList or IterableToListWithSymbolLookup or
        // IterableToListConvertHoles.
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: IterableToListMayPreserveHolesDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        // This builtin always returns a new JSArray and is thus safe to use even in the
        // presence of code that may call back into user-JS. This builtin will take the
        // fast path if the iterable is a fast array and the Array prototype and the
        // Symbol.iterator is untouched. The fast path skips the iterator and copies the
        // backing store to the new array. Note that if the array has holes, the holes
        // will be copied to the new array, which is inconsistent with the behavior of
        // an actual iteration, where holes should be replaced with undefined (if the
        // prototype has no elements). To maintain the correct behavior for holey
        // arrays, use the builtins IterableToList or IterableToListWithSymbolLookup or
        // IterableToListConvertHoles.
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { IteratorBuiltinsAssembler::dtor(this as *mut IteratorBuiltinsAssembler); }
}

impl Generate {
    /// This builtin always returns a new JSArray and is thus safe to use even in the
    /// presence of code that may call back into user-JS. This builtin will take the
    /// fast path if the iterable is a fast array and the Array prototype and the
    /// Symbol.iterator is untouched. The fast path skips the iterator and copies the
    /// backing store to the new array. Note that if the array has holes, the holes
    /// will be converted to undefined values in the new array (unlike
    /// IterableToListMayPreserveHoles builtin).
    pub unsafe fn IterableToListConvertHoles(state: *mut CodeAssemblerState) {
        // This builtin always returns a new JSArray and is thus safe to use even in the
        // presence of code that may call back into user-JS. This builtin will take the
        // fast path if the iterable is a fast array and the Array prototype and the
        // Symbol.iterator is untouched. The fast path skips the iterator and copies the
        // backing store to the new array. Note that if the array has holes, the holes
        // will be converted to undefined values in the new array (unlike
        // IterableToListMayPreserveHoles builtin).
        rt::local!(assembler, IterableToListConvertHolesAssembler);
        IterableToListConvertHolesAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"IterableToListConvertHoles".as_ptr(),
            c"../../src/builtins/builtins-iterator-gen.cc".as_ptr(),
            403,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base, builtin::IterableToListConvertHoles);
        IterableToListConvertHolesAssembler::GenerateIterableToListConvertHolesImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IterableToListConvertHolesAssembler {
    pub base: IteratorBuiltinsAssembler,
}

impl rt::Destroy for IterableToListConvertHolesAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut IterableToListConvertHolesAssembler) {
        IterableToListConvertHolesAssembler::dtor(this)
    }
}

impl IterableToListConvertHolesAssembler {
    pub unsafe fn GenerateIterableToListConvertHolesImpl(this: *mut Self) {
        let context = Self::Parameter_Context(
            this,
            IterableToListConvertHolesDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_35f68.p() }),
        );
        let iterable = Self::Parameter_Object(
            this,
            IterableToListConvertHolesDescriptor::kIterable,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_00b19.p() }),
        );
        let iterator_fn = Self::Parameter_Object(
            this,
            IterableToListConvertHolesDescriptor::kIteratorFn,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_47c49.p() }),
        );
        rt::local!(slow_path, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            slow_path,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _slow_path = rt::guard(slow_path);
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(
                TorqueGeneratedExportedMacrosAssembler::IsFastJSArrayWithNoCustomIteration(
                    &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
                    context,
                    iterable,
                ),
            ),
            slow_path,
            goto_hint::kNone,
        );
        // The fast path will convert holes to undefined values in the new array.
        CodeAssembler::TailCallBuiltin_Builtin_TNode_Object_T_1481::<Object>(
            &raw mut (*this).base.base.base_CodeAssembler,
            builtin::CloneFastJSArrayFillingHoles,
            TNode::<Object>::new_T::<Context>(context),
            iterable,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, slow_path);
        CodeAssembler::TailCallBuiltin_Builtin_TNode_Object_T_T_1481::<Object, Object>(
            &raw mut (*this).base.base.base_CodeAssembler,
            builtin::IterableToList,
            TNode::<Object>::new_T::<Context>(context),
            iterable,
            iterator_fn,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        IteratorBuiltinsAssembler::ctor(this as *mut IteratorBuiltinsAssembler, state);
        // This builtin always returns a new JSArray and is thus safe to use even in the
        // presence of code that may call back into user-JS. This builtin will take the
        // fast path if the iterable is a fast array and the Array prototype and the
        // Symbol.iterator is untouched. The fast path skips the iterator and copies the
        // backing store to the new array. Note that if the array has holes, the holes
        // will be converted to undefined values in the new array (unlike
        // IterableToListMayPreserveHoles builtin).
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: IterableToListConvertHolesDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        // This builtin always returns a new JSArray and is thus safe to use even in the
        // presence of code that may call back into user-JS. This builtin will take the
        // fast path if the iterable is a fast array and the Array prototype and the
        // Symbol.iterator is untouched. The fast path skips the iterator and copies the
        // backing store to the new array. Note that if the array has holes, the holes
        // will be converted to undefined values in the new array (unlike
        // IterableToListMayPreserveHoles builtin).
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: IterableToListConvertHolesDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        // This builtin always returns a new JSArray and is thus safe to use even in the
        // presence of code that may call back into user-JS. This builtin will take the
        // fast path if the iterable is a fast array and the Array prototype and the
        // Symbol.iterator is untouched. The fast path skips the iterator and copies the
        // backing store to the new array. Note that if the array has holes, the holes
        // will be converted to undefined values in the new array (unlike
        // IterableToListMayPreserveHoles builtin).
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { IteratorBuiltinsAssembler::dtor(this as *mut IteratorBuiltinsAssembler); }
}

impl IteratorBuiltinsAssembler {
    pub unsafe fn FastIterableToList_TypedCodeAssemblerVariable_JSArray_ptr(
        this: *mut Self,
        context: TNode<Context>,
        maybe_iterable: TNode<JSAny>,
        var_result: *mut TypedCodeAssemblerVariable<JSArray>,
        slow: *mut CodeAssemblerLabel,
    ) {
        rt::local!(done, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(done, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _done = rt::guard(done);
        CodeStubAssembler::GotoIfForceSlowPath(this as *mut CodeStubAssembler, slow);
        // Always call the `next()` builtins when the debugger is
        // active, to ensure we capture side-effects correctly.
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsDebugActive(this as *mut CodeStubAssembler)),
            slow,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                this as *mut CodeStubAssembler,
                TNode::<MaybeObject>::new_T::<JSAny>(maybe_iterable),
            )),
            slow,
            goto_hint::kNone,
        );
        let iterable =
            <CodeAssembler_CheckedNode<JSAny, true>>::to_TNode_JSAnyNotSmi(&mut CodeAssembler::Cast_T::<JSAny>(
                &raw mut (*this).base.base_CodeAssembler,
                maybe_iterable,
                rt::EMPTY.as_ptr(),
            ));
        // Check FastJSArrayForReadWithNoCustomIteration case.
        {
            rt::local!(check_next, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                check_next,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _check_next = rt::guard(check_next);
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(
                    TorqueGeneratedExportedMacrosAssembler::IsFastJSArrayForReadWithNoCustomIteration(
                        &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                        context,
                        TNode::<Object>::new_T::<JSAnyNotSmi>(iterable),
                    ),
                ),
                check_next,
                goto_hint::kNone,
            );
            // Fast path for fast JSArray.
            TypedCodeAssemblerVariable::<JSArray>::op_assign(
                var_result,
                <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSArray(&mut CodeAssembler::Cast_T::<Object>(
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssembler::CallBuiltin::<JSAnyNotSmi>(
                        &raw mut (*this).base.base_CodeAssembler,
                        builtin::CloneFastJSArrayFillingHoles,
                        TNode::<Object>::new_T::<Context>(context),
                        iterable,
                    ),
                    rt::EMPTY.as_ptr(),
                )),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, done);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, check_next);
        }
        // Check StringPrimitiveWithNoCustomIteration case.
        {
            rt::local!(if_fast, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_fast,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_fast = rt::guard(if_fast);
            rt::local!(check_next, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                check_next,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _check_next_2 = rt::guard(check_next);
            rt::local!(string_assembler, StringBuiltinsAssembler);
            StringBuiltinsAssembler::ctor(
                string_assembler,
                CodeAssembler::state(&raw mut (*this).base.base_CodeAssembler),
            );
            let _string_assembler = rt::guard(string_assembler);
            StringBuiltinsAssembler::BranchIfStringPrimitiveWithNoCustomIteration(
                string_assembler,
                iterable,
                if_fast,
                check_next,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_fast);
            let length = CodeStubAssembler::LoadStringLengthAsWord32(
                this as *mut CodeStubAssembler,
                <CodeAssembler_CheckedNode<JSAnyNotSmi, true>>::to_TNode_String_(&mut CodeAssembler::Cast_T::<
                    JSAnyNotSmi,
                >(
                    &raw mut (*this).base.base_CodeAssembler,
                    iterable,
                    rt::EMPTY.as_ptr(),
                )),
            );
            // Use string length as conservative approximation of number of
            // codepoints.
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Uint32GreaterThan(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<Word32T>::new_T::<Uint32T>(length),
                    TNode::<Word32T>::new_T::<Uint32T>(CodeAssembler::Uint32Constant(
                        &raw mut (*this).base.base_CodeAssembler,
                        JSArray::kMaxFastArrayLength,
                    )),
                )),
                slow,
                goto_hint::kNone,
            );
            TypedCodeAssemblerVariable::<JSArray>::op_assign(
                var_result,
                <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSArray(&mut CodeAssembler::Cast_T::<Object>(
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssembler::CallBuiltin::<JSAnyNotSmi>(
                        &raw mut (*this).base.base_CodeAssembler,
                        builtin::StringToList,
                        TNode::<Object>::new_T::<Context>(context),
                        iterable,
                    ),
                    rt::EMPTY.as_ptr(),
                )),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, done);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, check_next);
        }
        // Check FastIterableToListInterceptor case.
        {
            rt::local!(if_fast, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_fast,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_fast_2 = rt::guard(if_fast);
            rt::local!(check_next, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                check_next,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _check_next_3 = rt::guard(check_next);
            CodeStubAssembler::BranchIfFastIterableToListInterceptor(
                this as *mut CodeStubAssembler,
                iterable,
                if_fast,
                check_next,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_fast);
            let result = CodeAssembler::CallRuntime_FunctionId_TNode_Object_T_1410::<JSAnyNotSmi, Object>(
                &raw mut (*this).base.base_CodeAssembler,
                Runtime::kIterableToListWithInterceptor,
                TNode::<Object>::new_T::<Context>(context),
                iterable,
            );
            TypedCodeAssemblerVariable::<JSArray>::op_assign(
                var_result,
                <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSArray(&mut CodeAssembler::Cast_T::<Object>(
                    &raw mut (*this).base.base_CodeAssembler,
                    result,
                    rt::EMPTY.as_ptr(),
                )),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, done);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, check_next);
        }
        // Check IterableWithOriginalKeyOrValueMapIterator case.
        {
            rt::local!(if_fast, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_fast,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_fast_3 = rt::guard(if_fast);
            rt::local!(check_next, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                check_next,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _check_next_4 = rt::guard(check_next);
            BranchIfIterableWithOriginalKeyOrValueMapIterator(
                CodeAssembler::state(&raw mut (*this).base.base_CodeAssembler),
                TNode::<Object>::new_T::<JSAnyNotSmi>(iterable),
                context,
                if_fast,
                check_next,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_fast);
            TypedCodeAssemblerVariable::<JSArray>::op_assign(
                var_result,
                <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSArray(&mut CodeAssembler::Cast_T::<Object>(
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssembler::CallBuiltin::<JSAnyNotSmi>(
                        &raw mut (*this).base.base_CodeAssembler,
                        builtin::MapIteratorToList,
                        TNode::<Object>::new_T::<Context>(context),
                        iterable,
                    ),
                    rt::EMPTY.as_ptr(),
                )),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, done);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, check_next);
        }
        // Check IterableWithOriginalValueSetIterator case.
        {
            rt::local!(if_fast, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_fast,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_fast_4 = rt::guard(if_fast);
            rt::local!(check_next, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                check_next,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _check_next_5 = rt::guard(check_next);
            BranchIfIterableWithOriginalValueSetIterator(
                CodeAssembler::state(&raw mut (*this).base.base_CodeAssembler),
                TNode::<Object>::new_T::<JSAnyNotSmi>(iterable),
                context,
                if_fast,
                check_next,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_fast);
            TypedCodeAssemblerVariable::<JSArray>::op_assign(
                var_result,
                <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSArray(&mut CodeAssembler::Cast_T::<Object>(
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssembler::CallBuiltin::<JSAnyNotSmi>(
                        &raw mut (*this).base.base_CodeAssembler,
                        builtin::SetOrSetIteratorToList,
                        TNode::<Object>::new_T::<Context>(context),
                        iterable,
                    ),
                    rt::EMPTY.as_ptr(),
                )),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, done);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, check_next);
        }
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, slow);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, done);
    }

    pub unsafe fn FastIterableToList(
        this: *mut Self,
        context: TNode<Context>,
        iterable: TNode<JSAny>,
        slow: *mut CodeAssemblerLabel,
    ) -> TNode<JSArray> {
        rt::local!(var_fast_result, TypedCodeAssemblerVariable<JSArray>);
        TypedCodeAssemblerVariable::<JSArray>::ctor::<{ PhiMachineRepresentationOf_JSArray }>(
            var_fast_result,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_fast_result = rt::guard(var_fast_result);
        Self::FastIterableToList_TypedCodeAssemblerVariable_JSArray_ptr(this, context, iterable, var_fast_result, slow);
        TypedCodeAssemblerVariable::<JSArray>::value(var_fast_result)
    }
}

impl Generate {
    /// This builtin loads the property Symbol.iterator as the iterator, and has fast
    /// paths for fast arrays, for primitive strings, for sets and set iterators, and
    /// for map iterators. These fast paths will only be taken if Symbol.iterator and
    /// the Iterator prototype are not modified in a way that changes the original
    /// iteration behavior.
    /// * In case of fast holey arrays, holes will be converted to undefined to
    ///   reflect iteration semantics. Note that replacement by undefined is only
    ///   correct when the NoElements protector is valid.
    /// * In case of map/set iterators, there is an additional requirement that the
    ///   iterator is not partially consumed. To be spec-compliant, after spreading
    ///   the iterator is set to be exhausted.
    pub unsafe fn IterableToListWithSymbolLookup(state: *mut CodeAssemblerState) {
        // This builtin loads the property Symbol.iterator as the iterator, and has fast
        // paths for fast arrays, for primitive strings, for sets and set iterators, and
        // for map iterators. These fast paths will only be taken if Symbol.iterator and
        // the Iterator prototype are not modified in a way that changes the original
        // iteration behavior.
        // * In case of fast holey arrays, holes will be converted to undefined to
        //   reflect iteration semantics. Note that replacement by undefined is only
        //   correct when the NoElements protector is valid.
        // * In case of map/set iterators, there is an additional requirement that the
        //   iterator is not partially consumed. To be spec-compliant, after spreading
        //   the iterator is set to be exhausted.
        rt::local!(assembler, IterableToListWithSymbolLookupAssembler);
        IterableToListWithSymbolLookupAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"IterableToListWithSymbolLookup".as_ptr(),
            c"../../src/builtins/builtins-iterator-gen.cc".as_ptr(),
            536,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base, builtin::IterableToListWithSymbolLookup);
        IterableToListWithSymbolLookupAssembler::GenerateIterableToListWithSymbolLookupImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IterableToListWithSymbolLookupAssembler {
    pub base: IteratorBuiltinsAssembler,
}

impl rt::Destroy for IterableToListWithSymbolLookupAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut IterableToListWithSymbolLookupAssembler) {
        IterableToListWithSymbolLookupAssembler::dtor(this)
    }
}

impl IterableToListWithSymbolLookupAssembler {
    pub unsafe fn GenerateIterableToListWithSymbolLookupImpl(this: *mut Self) {
        let context = Self::Parameter_Context(
            this,
            IterableToListWithSymbolLookupDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_e8f11.p() }),
        );
        let iterable = Self::Parameter_JSAny(
            this,
            IterableToListWithSymbolLookupDescriptor::kIterable,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f1b19.p() }),
        );
        rt::local!(slow_path, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            slow_path,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _slow_path = rt::guard(slow_path);
        CodeStubAssembler::GotoIfForceSlowPath(&raw mut (*this).base.base, slow_path);
        rt::local!(var_result, TypedCodeAssemblerVariable<JSArray>);
        TypedCodeAssemblerVariable::<JSArray>::ctor::<{ PhiMachineRepresentationOf_JSArray }>(
            var_result,
            &raw mut (*this).base.base.base_CodeAssembler,
        );
        let _var_result = rt::guard(var_result);
        IteratorBuiltinsAssembler::FastIterableToList_TypedCodeAssemblerVariable_JSArray_ptr(
            this as *mut IteratorBuiltinsAssembler,
            context,
            iterable,
            var_result,
            slow_path,
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<JSArray>(TypedCodeAssemblerVariable::<JSArray>::value(var_result)),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, slow_path);
        let iterator_fn = TNode::<Object>::new_T::<JSAny>(IteratorBuiltinsAssembler::GetIteratorMethod(
            this as *mut IteratorBuiltinsAssembler,
            context,
            iterable,
        ));
        CodeAssembler::TailCallBuiltin_Builtin_TNode_Object_T_T_1481::<JSAny, Object>(
            &raw mut (*this).base.base.base_CodeAssembler,
            builtin::IterableToList,
            TNode::<Object>::new_T::<Context>(context),
            iterable,
            iterator_fn,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        IteratorBuiltinsAssembler::ctor(this as *mut IteratorBuiltinsAssembler, state);
        // This builtin loads the property Symbol.iterator as the iterator, and has fast
        // paths for fast arrays, for primitive strings, for sets and set iterators, and
        // for map iterators. These fast paths will only be taken if Symbol.iterator and
        // the Iterator prototype are not modified in a way that changes the original
        // iteration behavior.
        // * In case of fast holey arrays, holes will be converted to undefined to
        //   reflect iteration semantics. Note that replacement by undefined is only
        //   correct when the NoElements protector is valid.
        // * In case of map/set iterators, there is an additional requirement that the
        //   iterator is not partially consumed. To be spec-compliant, after spreading
        //   the iterator is set to be exhausted.
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: IterableToListWithSymbolLookupDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        // This builtin loads the property Symbol.iterator as the iterator, and has fast
        // paths for fast arrays, for primitive strings, for sets and set iterators, and
        // for map iterators. These fast paths will only be taken if Symbol.iterator and
        // the Iterator prototype are not modified in a way that changes the original
        // iteration behavior.
        // * In case of fast holey arrays, holes will be converted to undefined to
        //   reflect iteration semantics. Note that replacement by undefined is only
        //   correct when the NoElements protector is valid.
        // * In case of map/set iterators, there is an additional requirement that the
        //   iterator is not partially consumed. To be spec-compliant, after spreading
        //   the iterator is set to be exhausted.
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSAny(
        this: *mut Self,
        index: IterableToListWithSymbolLookupDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<JSAny> {
        // This builtin loads the property Symbol.iterator as the iterator, and has fast
        // paths for fast arrays, for primitive strings, for sets and set iterators, and
        // for map iterators. These fast paths will only be taken if Symbol.iterator and
        // the Iterator prototype are not modified in a way that changes the original
        // iteration behavior.
        // * In case of fast holey arrays, holes will be converted to undefined to
        //   reflect iteration semantics. Note that replacement by undefined is only
        //   correct when the NoElements protector is valid.
        // * In case of map/set iterators, there is an additional requirement that the
        //   iterator is not partially consumed. To be spec-compliant, after spreading
        //   the iterator is set to be exhausted.
        CodeAssembler::Parameter_JSAny(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { IteratorBuiltinsAssembler::dtor(this as *mut IteratorBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn GetIteratorWithFeedbackLazyDeoptContinuation(state: *mut CodeAssemblerState) {
        rt::local!(assembler, GetIteratorWithFeedbackLazyDeoptContinuationAssembler);
        GetIteratorWithFeedbackLazyDeoptContinuationAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"GetIteratorWithFeedbackLazyDeoptContinuation".as_ptr(),
            c"../../src/builtins/builtins-iterator-gen.cc".as_ptr(),
            556,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            &raw mut (*assembler).base.base,
            builtin::GetIteratorWithFeedbackLazyDeoptContinuation,
        );
        GetIteratorWithFeedbackLazyDeoptContinuationAssembler::GenerateGetIteratorWithFeedbackLazyDeoptContinuationImpl(
            assembler,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetIteratorWithFeedbackLazyDeoptContinuationAssembler {
    pub base: IteratorBuiltinsAssembler,
}

impl rt::Destroy for GetIteratorWithFeedbackLazyDeoptContinuationAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut GetIteratorWithFeedbackLazyDeoptContinuationAssembler) {
        GetIteratorWithFeedbackLazyDeoptContinuationAssembler::dtor(this)
    }
}

impl GetIteratorWithFeedbackLazyDeoptContinuationAssembler {
    pub unsafe fn GenerateGetIteratorWithFeedbackLazyDeoptContinuationImpl(this: *mut Self) {
        let context = Self::Parameter_Context(
            this,
            GetIteratorStackParameterDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_6ccd7.p() }),
        );
        let receiver = Self::Parameter_Object(
            this,
            GetIteratorStackParameterDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_09705.p() }),
        );
        // TODO(v8:10047): Use TaggedIndex here once TurboFan supports it.
        let call_slot_smi = Self::Parameter_Smi(
            this,
            GetIteratorStackParameterDescriptor::kCallSlot,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_62e02.p() }),
        );
        let feedback = Self::Parameter_FeedbackVector(
            this,
            GetIteratorStackParameterDescriptor::kFeedback,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_851c5.p() }),
        );
        let iterator_method = Self::Parameter_Object(
            this,
            GetIteratorStackParameterDescriptor::kResult,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f9659.p() }),
        );
        // Note, that the builtin also expects the call_slot as a Smi.
        let result = CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_T_T_1449::<
            Object,
            Object,
            Smi,
            FeedbackVector,
            Object,
        >(
            &raw mut (*this).base.base.base_CodeAssembler,
            builtin::CallIteratorWithFeedback,
            TNode::<Object>::new_T::<Context>(context),
            receiver,
            iterator_method,
            call_slot_smi,
            feedback,
        );
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base.base_CodeAssembler, result);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        IteratorBuiltinsAssembler::ctor(this as *mut IteratorBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: GetIteratorStackParameterDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_FeedbackVector(
        this: *mut Self,
        index: GetIteratorStackParameterDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<FeedbackVector> {
        CodeAssembler::Parameter_FeedbackVector(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: GetIteratorStackParameterDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Smi(
        this: *mut Self,
        index: GetIteratorStackParameterDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Smi> {
        CodeAssembler::Parameter_Smi(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { IteratorBuiltinsAssembler::dtor(this as *mut IteratorBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn CallIteratorWithFeedbackLazyDeoptContinuation(state: *mut CodeAssemblerState) {
        rt::local!(assembler, CallIteratorWithFeedbackLazyDeoptContinuationAssembler);
        CallIteratorWithFeedbackLazyDeoptContinuationAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"CallIteratorWithFeedbackLazyDeoptContinuation".as_ptr(),
            c"../../src/builtins/builtins-iterator-gen.cc".as_ptr(),
            572,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            &raw mut (*assembler).base.base,
            builtin::CallIteratorWithFeedbackLazyDeoptContinuation,
        );
        CallIteratorWithFeedbackLazyDeoptContinuationAssembler::GenerateCallIteratorWithFeedbackLazyDeoptContinuationImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallIteratorWithFeedbackLazyDeoptContinuationAssembler {
    pub base: IteratorBuiltinsAssembler,
}

impl rt::Destroy for CallIteratorWithFeedbackLazyDeoptContinuationAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallIteratorWithFeedbackLazyDeoptContinuationAssembler) {
        CallIteratorWithFeedbackLazyDeoptContinuationAssembler::dtor(this)
    }
}

impl CallIteratorWithFeedbackLazyDeoptContinuationAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        IteratorBuiltinsAssembler::ctor(this as *mut IteratorBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateCallIteratorWithFeedbackLazyDeoptContinuationImpl(this: *mut Self) {
        let context = Self::Parameter_Context(
            this,
            SingleParameterOnStackDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5b1f8.p() }),
        );
        let iterator = Self::Parameter_Object(
            this,
            SingleParameterOnStackDescriptor::kArgument,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_588fe.p() }),
        );
        CodeStubAssembler::ThrowIfNotJSReceiver(
            &raw mut (*this).base.base,
            context,
            iterator,
            message_template::kSymbolIteratorInvalid,
            rt::EMPTY.as_ptr(),
        );
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base.base_CodeAssembler, iterator);
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: SingleParameterOnStackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: SingleParameterOnStackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { IteratorBuiltinsAssembler::dtor(this as *mut IteratorBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn ForOfNextResultDeoptContinuation(state: *mut CodeAssemblerState) {
        rt::local!(assembler, ForOfNextResultDeoptContinuationAssembler);
        ForOfNextResultDeoptContinuationAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ForOfNextResultDeoptContinuation".as_ptr(),
            c"../../src/builtins/builtins-iterator-gen.cc".as_ptr(),
            581,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            &raw mut (*assembler).base.base,
            builtin::ForOfNextResultDeoptContinuation,
        );
        ForOfNextResultDeoptContinuationAssembler::GenerateForOfNextResultDeoptContinuationImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForOfNextResultDeoptContinuationAssembler {
    pub base: IteratorBuiltinsAssembler,
}

impl rt::Destroy for ForOfNextResultDeoptContinuationAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ForOfNextResultDeoptContinuationAssembler) {
        ForOfNextResultDeoptContinuationAssembler::dtor(this)
    }
}

impl ForOfNextResultDeoptContinuationAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        IteratorBuiltinsAssembler::ctor(this as *mut IteratorBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateForOfNextResultDeoptContinuationImpl(this: *mut Self) {
        let context = Self::Parameter_Context(
            this,
            ForOfNextResultDeoptContinuationDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_0cac0.p() }),
        );
        let result_object = Self::Parameter_Object(
            this,
            ForOfNextResultDeoptContinuationDescriptor::kResultObject,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_3a88a78eb4618d1d.p() }),
        );
        rt::local!(is_jsreceiver, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            is_jsreceiver,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _is_jsreceiver = rt::guard(is_jsreceiver);
        rt::local!(if_notjsreceiver, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_notjsreceiver,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _if_notjsreceiver = rt::guard(if_notjsreceiver);
        CodeStubAssembler::BranchIfJSReceiver(
            &raw mut (*this).base.base,
            result_object,
            is_jsreceiver,
            if_notjsreceiver,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, is_jsreceiver);
        let var_done = TNode::<Object>::new_T::<JSAny>(CodeStubAssembler::GetProperty(
            &raw mut (*this).base.base,
            context,
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSAny(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base.base_CodeAssembler,
                result_object,
                rt::EMPTY.as_ptr(),
            )),
            Handle::<Name>::new_T_172::<InternalizedString>(FactoryBase::<Factory>::internal_done_string_15b91(
                CodeAssembler::factory(&raw const (*this).base.base.base_CodeAssembler) as *mut FactoryBase<Factory>,
            )),
        ));
        rt::local!(if_done, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_done,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_done = rt::guard(if_done);
        rt::local!(if_not_done, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_not_done,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_not_done = rt::guard(if_not_done);
        CodeStubAssembler::BranchIfToBooleanIsTrue(&raw mut (*this).base.base, var_done, if_done, if_not_done);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, if_done);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<ReadOnly<TheHole>>(CodeStubAssembler::TheHoleConstant(&raw mut (*this).base.base)),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, if_not_done);
        let value = TNode::<Object>::new_T::<JSAny>(CodeStubAssembler::GetProperty(
            &raw mut (*this).base.base,
            context,
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSAny(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base.base_CodeAssembler,
                result_object,
                rt::EMPTY.as_ptr(),
            )),
            Handle::<Name>::new_T_172::<InternalizedString>(FactoryBase::<Factory>::internal_value_string_cbbd6(
                CodeAssembler::factory(&raw const (*this).base.base.base_CodeAssembler) as *mut FactoryBase<Factory>,
            )),
        ));
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base.base_CodeAssembler, value);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, if_notjsreceiver);
        CodeAssembler::CallRuntime_FunctionId_TNode_Object_TNode_Object_1410::<Object>(
            &raw mut (*this).base.base.base_CodeAssembler,
            Runtime::kThrowIteratorResultNotAnObject,
            TNode::<Object>::new_T::<Context>(context),
            result_object,
        );
        CodeAssembler::Unreachable(&raw mut (*this).base.base.base_CodeAssembler);
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: ForOfNextResultDeoptContinuationDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: ForOfNextResultDeoptContinuationDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { IteratorBuiltinsAssembler::dtor(this as *mut IteratorBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn ForOfNextLoadDoneLazyDeoptContinuation(state: *mut CodeAssemblerState) {
        rt::local!(assembler, ForOfNextLoadDoneLazyDeoptContinuationAssembler);
        ForOfNextLoadDoneLazyDeoptContinuationAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ForOfNextLoadDoneLazyDeoptContinuation".as_ptr(),
            c"../../src/builtins/builtins-iterator-gen.cc".as_ptr(),
            612,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            &raw mut (*assembler).base.base,
            builtin::ForOfNextLoadDoneLazyDeoptContinuation,
        );
        ForOfNextLoadDoneLazyDeoptContinuationAssembler::GenerateForOfNextLoadDoneLazyDeoptContinuationImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForOfNextLoadDoneLazyDeoptContinuationAssembler {
    pub base: IteratorBuiltinsAssembler,
}

impl rt::Destroy for ForOfNextLoadDoneLazyDeoptContinuationAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ForOfNextLoadDoneLazyDeoptContinuationAssembler) {
        ForOfNextLoadDoneLazyDeoptContinuationAssembler::dtor(this)
    }
}

impl ForOfNextLoadDoneLazyDeoptContinuationAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        IteratorBuiltinsAssembler::ctor(this as *mut IteratorBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateForOfNextLoadDoneLazyDeoptContinuationImpl(this: *mut Self) {
        let context = Self::Parameter_Context(
            this,
            ForOfNextLoadDoneLazyDeoptContinuationDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ab510.p() }),
        );
        let result_object = Self::Parameter_Object(
            this,
            ForOfNextLoadDoneLazyDeoptContinuationDescriptor::kResultObject,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_2e9e4.p() }),
        );
        let done = Self::Parameter_Object(
            this,
            ForOfNextLoadDoneLazyDeoptContinuationDescriptor::kDone,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_89419.p() }),
        );
        rt::local!(if_done, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_done,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_done = rt::guard(if_done);
        rt::local!(if_not_done, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_not_done,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_not_done = rt::guard(if_not_done);
        CodeStubAssembler::BranchIfToBooleanIsTrue(&raw mut (*this).base.base, done, if_done, if_not_done);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, if_done);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<ReadOnly<TheHole>>(CodeStubAssembler::TheHoleConstant(&raw mut (*this).base.base)),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, if_not_done);
        let value = TNode::<Object>::new_T::<JSAny>(CodeStubAssembler::GetProperty(
            &raw mut (*this).base.base,
            context,
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSAny(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base.base_CodeAssembler,
                result_object,
                rt::EMPTY.as_ptr(),
            )),
            Handle::<Name>::new_T_172::<InternalizedString>(FactoryBase::<Factory>::internal_value_string_cbbd6(
                CodeAssembler::factory(&raw const (*this).base.base.base_CodeAssembler) as *mut FactoryBase<Factory>,
            )),
        ));
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base.base_CodeAssembler, value);
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: ForOfNextLoadDoneLazyDeoptContinuationDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: ForOfNextLoadDoneLazyDeoptContinuationDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { IteratorBuiltinsAssembler::dtor(this as *mut IteratorBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn ForOfNextLoadValueEagerDeoptContinuation(state: *mut CodeAssemblerState) {
        rt::local!(assembler, ForOfNextLoadValueEagerDeoptContinuationAssembler);
        ForOfNextLoadValueEagerDeoptContinuationAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ForOfNextLoadValueEagerDeoptContinuation".as_ptr(),
            c"../../src/builtins/builtins-iterator-gen.cc".as_ptr(),
            634,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            &raw mut (*assembler).base.base,
            builtin::ForOfNextLoadValueEagerDeoptContinuation,
        );
        ForOfNextLoadValueEagerDeoptContinuationAssembler::GenerateForOfNextLoadValueEagerDeoptContinuationImpl(
            assembler,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForOfNextLoadValueEagerDeoptContinuationAssembler {
    pub base: IteratorBuiltinsAssembler,
}

impl rt::Destroy for ForOfNextLoadValueEagerDeoptContinuationAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ForOfNextLoadValueEagerDeoptContinuationAssembler) {
        ForOfNextLoadValueEagerDeoptContinuationAssembler::dtor(this)
    }
}

impl ForOfNextLoadValueEagerDeoptContinuationAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        IteratorBuiltinsAssembler::ctor(this as *mut IteratorBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateForOfNextLoadValueEagerDeoptContinuationImpl(this: *mut Self) {
        let context = Self::Parameter_Context(
            this,
            ForOfNextLoadValueEagerDeoptContinuationDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_7c335.p() }),
        );
        let result_object = Self::Parameter_Object(
            this,
            ForOfNextLoadValueEagerDeoptContinuationDescriptor::kResultObject,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f6692.p() }),
        );
        let value = TNode::<Object>::new_T::<JSAny>(CodeStubAssembler::GetProperty(
            &raw mut (*this).base.base,
            context,
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSAny(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base.base_CodeAssembler,
                result_object,
                rt::EMPTY.as_ptr(),
            )),
            Handle::<Name>::new_T_172::<InternalizedString>(FactoryBase::<Factory>::internal_value_string_cbbd6(
                CodeAssembler::factory(&raw const (*this).base.base.base_CodeAssembler) as *mut FactoryBase<Factory>,
            )),
        ));
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base.base_CodeAssembler, value);
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: ForOfNextLoadValueEagerDeoptContinuationDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: ForOfNextLoadValueEagerDeoptContinuationDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { IteratorBuiltinsAssembler::dtor(this as *mut IteratorBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn ForOfNextLoadValueLazyDeoptContinuation(state: *mut CodeAssemblerState) {
        rt::local!(assembler, ForOfNextLoadValueLazyDeoptContinuationAssembler);
        ForOfNextLoadValueLazyDeoptContinuationAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ForOfNextLoadValueLazyDeoptContinuation".as_ptr(),
            c"../../src/builtins/builtins-iterator-gen.cc".as_ptr(),
            644,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            &raw mut (*assembler).base.base,
            builtin::ForOfNextLoadValueLazyDeoptContinuation,
        );
        ForOfNextLoadValueLazyDeoptContinuationAssembler::GenerateForOfNextLoadValueLazyDeoptContinuationImpl(
            assembler,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForOfNextLoadValueLazyDeoptContinuationAssembler {
    pub base: IteratorBuiltinsAssembler,
}

impl rt::Destroy for ForOfNextLoadValueLazyDeoptContinuationAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ForOfNextLoadValueLazyDeoptContinuationAssembler) {
        ForOfNextLoadValueLazyDeoptContinuationAssembler::dtor(this)
    }
}

impl ForOfNextLoadValueLazyDeoptContinuationAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        IteratorBuiltinsAssembler::ctor(this as *mut IteratorBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateForOfNextLoadValueLazyDeoptContinuationImpl(this: *mut Self) {
        let value = Self::Parameter_Object(
            this,
            ForOfNextLoadValueLazyDeoptContinuationDescriptor::kValue,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_23480.p() }),
        );
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base.base_CodeAssembler, value);
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: ForOfNextLoadValueLazyDeoptContinuationDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { IteratorBuiltinsAssembler::dtor(this as *mut IteratorBuiltinsAssembler); }
}

impl Generate {
    /// This builtin creates a FixedArray based on an Iterable and doesn't have a
    /// fast path for anything.
    pub unsafe fn IterableToFixedArrayWithSymbolLookupSlow(state: *mut CodeAssemblerState) {
        // This builtin creates a FixedArray based on an Iterable and doesn't have a
        // fast path for anything.
        rt::local!(assembler, IterableToFixedArrayWithSymbolLookupSlowAssembler);
        IterableToFixedArrayWithSymbolLookupSlowAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"IterableToFixedArrayWithSymbolLookupSlow".as_ptr(),
            c"../../src/builtins/builtins-iterator-gen.cc".as_ptr(),
            652,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            &raw mut (*assembler).base.base,
            builtin::IterableToFixedArrayWithSymbolLookupSlow,
        );
        IterableToFixedArrayWithSymbolLookupSlowAssembler::GenerateIterableToFixedArrayWithSymbolLookupSlowImpl(
            assembler,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IterableToFixedArrayWithSymbolLookupSlowAssembler {
    pub base: IteratorBuiltinsAssembler,
}

impl rt::Destroy for IterableToFixedArrayWithSymbolLookupSlowAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut IterableToFixedArrayWithSymbolLookupSlowAssembler) {
        IterableToFixedArrayWithSymbolLookupSlowAssembler::dtor(this)
    }
}

impl IterableToFixedArrayWithSymbolLookupSlowAssembler {
    pub unsafe fn GenerateIterableToFixedArrayWithSymbolLookupSlowImpl(this: *mut Self) {
        let context = Self::Parameter_Context(
            this,
            IterableToFixedArrayWithSymbolLookupSlowDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_0b186.p() }),
        );
        let iterable = Self::Parameter_JSAny(
            this,
            IterableToFixedArrayWithSymbolLookupSlowDescriptor::kIterable,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_53137.p() }),
        );
        let iterator_fn = TNode::<Object>::new_T::<JSAny>(IteratorBuiltinsAssembler::GetIteratorMethod(
            this as *mut IteratorBuiltinsAssembler,
            context,
            iterable,
        ));
        CodeAssembler::TailCallBuiltin_Builtin_TNode_Object_T_T_1481::<JSAny, Object>(
            &raw mut (*this).base.base.base_CodeAssembler,
            builtin::IterableToFixedArray,
            TNode::<Object>::new_T::<Context>(context),
            iterable,
            iterator_fn,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        IteratorBuiltinsAssembler::ctor(this as *mut IteratorBuiltinsAssembler, state);
        // This builtin creates a FixedArray based on an Iterable and doesn't have a
        // fast path for anything.
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: IterableToFixedArrayWithSymbolLookupSlowDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        // This builtin creates a FixedArray based on an Iterable and doesn't have a
        // fast path for anything.
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSAny(
        this: *mut Self,
        index: IterableToFixedArrayWithSymbolLookupSlowDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<JSAny> {
        // This builtin creates a FixedArray based on an Iterable and doesn't have a
        // fast path for anything.
        CodeAssembler::Parameter_JSAny(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { IteratorBuiltinsAssembler::dtor(this as *mut IteratorBuiltinsAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratorBuiltinsAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for IteratorBuiltinsAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut IteratorBuiltinsAssembler) { IteratorBuiltinsAssembler::dtor(this) }
}

impl IteratorBuiltinsAssembler {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn IteratorStep_optional_TNode_Map(
        this: *mut Self,
        context: TNode<Context>,
        iterator: *const TorqueStructIteratorRecord,
        fast_iterator_result_map: __Cr_optional_15d95<TNode<Map>>,
        if_done: *mut CodeAssemblerLabel,
    ) -> TNode<JSReceiver> {
        Self::IteratorStep(this, context, iterator, if_done, fast_iterator_result_map)
    }

    #[inline]
    pub unsafe fn IteratorComplete_optional_TNode_Map(
        this: *mut Self,
        context: TNode<Context>,
        iterator: TNode<JSAnyNotSmi>,
        fast_iterator_result_map: __Cr_optional_15d95<TNode<Map>>,
        if_done: *mut CodeAssemblerLabel,
    ) {
        Self::IteratorComplete(this, context, iterator, if_done, fast_iterator_result_map);
    }
}
