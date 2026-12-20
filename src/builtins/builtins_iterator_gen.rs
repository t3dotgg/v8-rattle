// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-iterator-gen.cc, src/builtins/builtins-iterator-gen.h

use crate::builtin_definitions::builtin;
use crate::gen_::torque_generated::csa_types::TorqueStructIteratorRecord;
use crate::gen_::torque_generated::exported_macros_assembler::TorqueGeneratedExportedMacrosAssembler;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::source_location::source_location;
use crate::src::builtins::builtins::Generate;
use crate::src::builtins::builtins_collections_gen::{
    BranchIfIterableWithOriginalKeyOrValueMapIterator, BranchIfIterableWithOriginalValueSetIterator,
};
use crate::src::builtins::builtins_string_gen::StringBuiltinsAssembler;
use crate::src::builtins::copies::lib::__functional::function::__Cr_function_fn_a44ef;
use crate::src::builtins::copies::lib::__optional::optional::optional_TNode_Map;
use crate::src::builtins::copies::lib::initializer_list::initializer_list_CodeAssemblerVariable_ptr;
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
use crate::src::builtins::copies::src::codegen::tnode::{
    TNode_FeedbackVector, TNode_JSAnyNotSmi, TNode_JSReceiver, TNode_Union_TheHole_JSMessageObject,
};
use crate::src::builtins::copies::src::compiler::code_assembler::{
    CodeAssembler_CheckedNode_JSAnyNotSmi_1, CodeAssembler_CheckedNode_JSAny_1, CodeAssembler_CheckedNode_Object_1,
    TypedCodeAssemblerVariable_FixedArray, TypedCodeAssemblerVariable_IntPtrT, TypedCodeAssemblerVariable_JSAny,
    TypedCodeAssemblerVariable_JSArray,
};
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
    TNode_0ae0, TNode_BoolT, TNode_Context, TNode_FixedArray, TNode_HeapObject, TNode_Int32T, TNode_IntegralT,
    TNode_JSAny, TNode_JSArray, TNode_MaybeObject, TNode_Object, TNode_Smi, TNode_Word32T, TNode_WordT,
};
use crate::src::common::globals::{branch_hint, goto_hint};
use crate::src::common::message_template::message_template;
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerLabel, CodeAssemblerState, CodeAssemblerVariable, ScopedExceptionHandler,
    TypedCodeAssemblerVariable_Object,
};
use crate::src::copies::lib::__functional::function::__Cr_function_fn_b4b16;
use crate::src::handles::handles::Handle_Name;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_objects::JSIteratorResult;
use crate::src::runtime::runtime::Runtime;

impl IteratorBuiltinsAssembler {
    pub unsafe fn GetIteratorMethod(this: *mut Self, context: TNode_Context, object: TNode_JSAny) -> TNode_JSAny {
        CodeStubAssembler::GetProperty(
            this as *mut CodeStubAssembler,
            context,
            object,
            Handle_Name::new_Symbol(FactoryBase_Factory::iterator_symbol(CodeAssembler::factory(
                &raw const (*this).base.base_CodeAssembler,
            ) as *mut FactoryBase_Factory)),
        )
    }

    pub unsafe fn GetIterator(
        this: *mut Self,
        context: TNode_Context,
        object: TNode_JSAny,
    ) -> TorqueStructIteratorRecord {
        let method = TNode_Object::new_JSAny(Self::GetIteratorMethod(this, context, object));
        Self::GetIterator_TNode_Object(this, context, object, method)
    }

    pub unsafe fn GetIterator_TNode_Object(
        this: *mut Self,
        context: TNode_Context,
        object: TNode_JSAny,
        method: TNode_Object,
    ) -> TorqueStructIteratorRecord {
        let mut if_not_callable = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_not_callable,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _if_not_callable = rt::guard(&raw mut if_not_callable);
        let mut if_callable = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_callable,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_callable = rt::guard(&raw mut if_callable);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                this as *mut CodeStubAssembler,
                TNode_MaybeObject::new_Object(method),
            )),
            &raw mut if_not_callable,
            goto_hint::kNone,
        );
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsCallable(
                this as *mut CodeStubAssembler,
                CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_Object(
                    &raw mut (*this).base.base_CodeAssembler,
                    method,
                    rt::EMPTY.as_ptr(),
                )),
            )),
            &raw mut if_callable,
            &raw mut if_not_callable,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_not_callable);
        CodeAssembler::CallRuntime_Object_TNode_JSAny(
            &raw mut (*this).base.base_CodeAssembler,
            Runtime::kThrowIteratorError,
            TNode_Object::new_Context(context),
            object,
        );
        CodeAssembler::Unreachable(&raw mut (*this).base.base_CodeAssembler);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_callable);
        {
            let iterator = CodeStubAssembler::Call_Object(this as *mut CodeStubAssembler, context, method, object);
            let mut get_next = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut get_next,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _get_next = rt::guard(&raw mut get_next);
            let mut if_notobject = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut if_notobject,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kDeferred,
            );
            let _if_notobject = rt::guard(&raw mut if_notobject);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                    this as *mut CodeStubAssembler,
                    TNode_MaybeObject::new_JSAny(iterator),
                )),
                &raw mut if_notobject,
                goto_hint::kNone,
            );
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::JSAnyIsNotPrimitive(
                    this as *mut CodeStubAssembler,
                    CodeAssembler_CheckedNode_JSAny_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_JSAny(
                        &raw mut (*this).base.base_CodeAssembler,
                        iterator,
                        rt::EMPTY.as_ptr(),
                    )),
                )),
                &raw mut get_next,
                &raw mut if_notobject,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_notobject);
            CodeAssembler::CallRuntime_Object(
                &raw mut (*this).base.base_CodeAssembler,
                Runtime::kThrowSymbolIteratorInvalid,
                TNode_Object::new_Context(context),
            );
            CodeAssembler::Unreachable(&raw mut (*this).base.base_CodeAssembler);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut get_next);
            let next = CodeStubAssembler::GetProperty(
                this as *mut CodeStubAssembler,
                context,
                iterator,
                Handle_Name::new_InternalizedString(FactoryBase_Factory::next_string(CodeAssembler::factory(
                    &raw const (*this).base.base_CodeAssembler,
                )
                    as *mut FactoryBase_Factory)),
            );
            TorqueStructIteratorRecord { object: TNode_JSReceiver::UncheckedCast(iterator.to_Node_ptr()), next }
        }
    }

    pub unsafe fn IteratorStep(
        this: *mut Self,
        context: TNode_Context,
        iterator: *const TorqueStructIteratorRecord,
        if_done: *mut CodeAssemblerLabel,
        fast_iterator_result_map: optional_TNode_Map,
    ) -> TNode_JSReceiver {
        // IteratorStep is used at the top of iterator loops, so check for stack
        // overflow and process pending interrupts here.
        CodeStubAssembler::PerformStackCheck(this as *mut CodeStubAssembler, context);
        // 1. a. Let result be ? Invoke(iterator, "next", « »).
        let result = CodeStubAssembler::Call_JSAny_TNode_JSReceiver(
            this as *mut CodeStubAssembler,
            context,
            (*iterator).next,
            (*iterator).object,
        );
        // 3. If Type(result) is not Object, throw a TypeError exception.
        let mut if_notobject = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_notobject,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _if_notobject = rt::guard(&raw mut if_notobject);
        let mut return_result = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut return_result,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _return_result = rt::guard(&raw mut return_result);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                this as *mut CodeStubAssembler,
                TNode_MaybeObject::new_JSAny(result),
            )),
            &raw mut if_notobject,
            goto_hint::kNone,
        );
        let heap_object_result = CodeAssembler_CheckedNode_JSAny_1::to_TNode_JSAnyNotSmi_JSAnyNotSmi(
            &mut CodeAssembler::Cast_JSAny(&raw mut (*this).base.base_CodeAssembler, result, rt::EMPTY.as_ptr()),
        );
        let result_map = CodeStubAssembler::LoadMap(
            this as *mut CodeStubAssembler,
            TNode_HeapObject::new_JSAnyNotSmi(heap_object_result),
        );
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::JSAnyIsNotPrimitiveMap(
                this as *mut CodeStubAssembler,
                result_map,
            )),
            &raw mut if_notobject,
            goto_hint::kNone,
        );
        // IteratorComplete
        // 2. Return ToBoolean(? Get(iterResult, "done")).
        Self::IteratorComplete(this, context, heap_object_result, if_done, fast_iterator_result_map);
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut return_result);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_notobject);
        CodeAssembler::CallRuntime_Object_TNode_JSAny(
            &raw mut (*this).base.base_CodeAssembler,
            Runtime::kThrowIteratorResultNotAnObject,
            TNode_Object::new_Context(context),
            result,
        );
        CodeAssembler::Unreachable(&raw mut (*this).base.base_CodeAssembler);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut return_result);
        CodeAssembler_CheckedNode_JSAnyNotSmi_1::to_TNode_JSReceiver_JSReceiver(&mut CodeAssembler::Cast_JSAnyNotSmi(
            &raw mut (*this).base.base_CodeAssembler,
            heap_object_result,
            rt::EMPTY.as_ptr(),
        ))
    }

    pub unsafe fn IteratorComplete(
        this: *mut Self,
        context: TNode_Context,
        iterator: TNode_JSAnyNotSmi,
        if_done: *mut CodeAssemblerLabel,
        mut fast_iterator_result_map: optional_TNode_Map,
    ) {
        let mut return_result = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut return_result,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _return_result = rt::guard(&raw mut return_result);
        let result_map =
            CodeStubAssembler::LoadMap(this as *mut CodeStubAssembler, TNode_HeapObject::new_JSAnyNotSmi(iterator));
        if fast_iterator_result_map.to_bool() {
            // Fast iterator result case:
            let mut if_generic = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut if_generic,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_generic = rt::guard(&raw mut if_generic);
            // 4. Return result.
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                    this as *mut CodeStubAssembler,
                    TNode_0ae0::new_Map(result_map),
                    TNode_0ae0::new_Map(*optional_TNode_Map::op_deref(&raw mut fast_iterator_result_map)),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_0d05f.p() }),
                )),
                &raw mut if_generic,
                goto_hint::kNone,
            );
            // 2. Return ToBoolean(? Get(iterResult, "done")).
            let done = CodeStubAssembler::LoadObjectField(
                this as *mut CodeStubAssembler,
                TNode_HeapObject::new_JSAnyNotSmi(iterator),
                JSIteratorResult::kDoneOffset as i32,
            );
            CodeStubAssembler::BranchIfToBooleanIsTrue(
                this as *mut CodeStubAssembler,
                done,
                if_done,
                &raw mut return_result,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_generic);
        }
        // Generic iterator result case:
        // 2. Return ToBoolean(? Get(iterResult, "done")).
        let done = CodeStubAssembler::GetProperty(
            this as *mut CodeStubAssembler,
            context,
            TNode_JSAny::new_JSAnyNotSmi(iterator),
            Handle_Name::new_InternalizedString(FactoryBase_Factory::done_string(CodeAssembler::factory(
                &raw const (*this).base.base_CodeAssembler,
            )
                as *mut FactoryBase_Factory)),
        );
        CodeStubAssembler::BranchIfToBooleanIsTrue(
            this as *mut CodeStubAssembler,
            TNode_Object::new_JSAny(done),
            if_done,
            &raw mut return_result,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut return_result);
    }

    pub unsafe fn IteratorValue(
        this: *mut Self,
        context: TNode_Context,
        result: TNode_JSReceiver,
        mut fast_iterator_result_map: optional_TNode_Map,
    ) -> TNode_JSAny {
        let mut exit = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut exit,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _exit = rt::guard(&raw mut exit);
        let mut var_value = rt::room!(TypedCodeAssemblerVariable_JSAny);
        TypedCodeAssemblerVariable_JSAny::ctor(&raw mut var_value, &raw mut (*this).base.base_CodeAssembler);
        let _var_value = rt::guard(&raw mut var_value);
        if fast_iterator_result_map.to_bool() {
            // Fast iterator result case:
            let mut if_generic = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut if_generic,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_generic = rt::guard(&raw mut if_generic);
            let map =
                CodeStubAssembler::LoadMap(this as *mut CodeStubAssembler, TNode_HeapObject::new_JSReceiver(result));
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                    this as *mut CodeStubAssembler,
                    TNode_0ae0::new_Map(map),
                    TNode_0ae0::new_Map(*optional_TNode_Map::op_deref(&raw mut fast_iterator_result_map)),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_06715.p() }),
                )),
                &raw mut if_generic,
                goto_hint::kNone,
            );
            TypedCodeAssemblerVariable_JSAny::op_assign(
                &raw mut var_value,
                CodeAssembler_CheckedNode_Object_1::to_TNode_JSAny_JSAny(&mut CodeAssembler::Cast_Object(
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeStubAssembler::LoadObjectField(
                        this as *mut CodeStubAssembler,
                        TNode_HeapObject::new_JSReceiver(result),
                        JSIteratorResult::kValueOffset as i32,
                    ),
                    rt::EMPTY.as_ptr(),
                )),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut exit);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_generic);
        }
        // Generic iterator result case:
        TypedCodeAssemblerVariable_JSAny::op_assign(
            &raw mut var_value,
            CodeStubAssembler::GetProperty(
                this as *mut CodeStubAssembler,
                context,
                TNode_JSAny::new_JSReceiver(result),
                Handle_Name::new_InternalizedString(FactoryBase_Factory::value_string(CodeAssembler::factory(
                    &raw const (*this).base.base_CodeAssembler,
                )
                    as *mut FactoryBase_Factory)),
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut exit);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut exit);
        TypedCodeAssemblerVariable_JSAny::value(&raw const var_value)
    }

    pub unsafe fn Iterate(
        this: *mut Self,
        context: TNode_Context,
        iterable: TNode_JSAny,
        func: *mut __Cr_function_fn_b4b16,
        merged_variables: initializer_list_CodeAssemblerVariable_ptr,
    ) {
        Self::internal_Iterate_TNode_Context_TNode_JSAny_TNode_Object_function_0d890(
            this,
            context,
            iterable,
            TNode_Object::new_JSAny(Self::GetIteratorMethod(this, context, iterable)),
            &mut rt::scoped(__Cr_function_fn_b4b16::new_function_fn_ref(func)).0,
            merged_variables,
        );
    }

    pub unsafe fn internal_Iterate_TNode_Context_TNode_JSAny_TNode_Object_function_0d890(
        this: *mut Self,
        context: TNode_Context,
        iterable: TNode_JSAny,
        iterable_fn: TNode_Object,
        func: *mut __Cr_function_fn_b4b16,
        merged_variables: initializer_list_CodeAssemblerVariable_ptr,
    ) {
        {
            rt::large_temp!(t_1, __Cr_function_fn_a44ef);
            rt::temp!(t_2, __Cr_function_fn_b4b16);
            __Cr_function_fn_a44ef::__Cr_ctor_Lambda_void_Lambda_647_3cc97(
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
                    *t_2.p() = __Cr_function_fn_b4b16::new_function_fn_ref(func);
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
    pub unsafe fn call(this: *const Self) -> TNode_BoolT {
        CodeAssembler::Int32TrueConstant(&raw mut (*(*this).this_).base.base_CodeAssembler)
    }
}

impl IteratorBuiltinsAssembler {
    pub unsafe fn internal_Iterate_TNode_Context_TNode_JSAny_TNode_Object_function_82eb6(
        this: *mut Self,
        context: TNode_Context,
        iterable: TNode_JSAny,
        iterable_fn: TNode_Object,
        condition: *mut __Cr_function_fn_a44ef,
        func: *mut __Cr_function_fn_b4b16,
        merged_variables: initializer_list_CodeAssemblerVariable_ptr,
    ) {
        let mut done = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut done,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _done = rt::guard(&raw mut done);
        let mut early_break = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut early_break,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _early_break = rt::guard(&raw mut early_break);
        let iterator_record = Self::GetIterator_TNode_Object(this, context, iterable, iterable_fn);
        let mut if_exception = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_exception,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _if_exception = rt::guard(&raw mut if_exception);
        let mut var_exception = rt::room!(TypedCodeAssemblerVariable_Object);
        TypedCodeAssemblerVariable_Object::ctor(&raw mut var_exception, &raw mut (*this).base.base_CodeAssembler);
        let _var_exception = rt::guard(&raw mut var_exception);
        let mut loop_start = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_initializer_list_CodeAssemblerVariable_ptr(
            &raw mut loop_start,
            &raw mut (*this).base.base_CodeAssembler,
            merged_variables,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _loop_start = rt::guard(&raw mut loop_start);
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut loop_start);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut loop_start);
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(__Cr_function_fn_a44ef::call(condition)),
            &raw mut early_break,
            goto_hint::kNone,
        );
        let next = Self::IteratorStep(
            this,
            context,
            &raw const iterator_record,
            &raw mut done,
            optional_TNode_Map::new(nullopt),
        );
        let next_value =
            TNode_Object::new_JSAny(Self::IteratorValue(this, context, next, optional_TNode_Map::new(nullopt)));
        {
            let mut handler = rt::room!(ScopedExceptionHandler);
            ScopedExceptionHandler::ctor_CodeAssemblerLabel_ptr(
                &raw mut handler,
                &raw mut (*this).base.base_CodeAssembler,
                &raw mut if_exception,
                &raw mut var_exception,
            );
            let _handler = rt::guard(&raw mut handler);
            __Cr_function_fn_b4b16::call(func, next_value);
        }
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut loop_start);
        if CodeAssemblerLabel::is_used(&raw const early_break) {
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut early_break);
            TorqueGeneratedExportedMacrosAssembler::IteratorClose(
                &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                context,
                iterator_record,
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut done);
        }
        if CodeAssemblerLabel::is_used(&raw const if_exception) {
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_exception);
            let message = TNode_HeapObject::new_Union_TheHole_JSMessageObject(CodeStubAssembler::GetPendingMessage(
                this as *mut CodeStubAssembler,
            ));
            CodeStubAssembler::SetPendingMessage(
                this as *mut CodeStubAssembler,
                TNode_Union_TheHole_JSMessageObject::new_ReadOnly_TheHole(CodeStubAssembler::TheHoleConstant(
                    this as *mut CodeStubAssembler,
                )),
            );
            TorqueGeneratedExportedMacrosAssembler::IteratorCloseOnException(
                &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                context,
                iterator_record.object,
            );
            CodeAssembler::CallRuntime_Object_ea32(
                &raw mut (*this).base.base_CodeAssembler,
                Runtime::kReThrowWithMessage,
                TNode_Object::new_Context(context),
                TypedCodeAssemblerVariable_Object::value(&raw const var_exception),
                message,
            );
            CodeAssembler::Unreachable(&raw mut (*this).base.base_CodeAssembler);
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut done);
    }

    pub unsafe fn IterableToList(
        this: *mut Self,
        context: TNode_Context,
        iterable: TNode_JSAny,
        iterator_fn: TNode_Object,
    ) -> TNode_JSArray {
        let mut values = rt::room!(GrowableFixedArray);
        GrowableFixedArray::ctor(&raw mut values, CodeAssembler::state(&raw mut (*this).base.base_CodeAssembler));
        let _values = rt::guard(&raw mut values);
        Self::FillFixedArrayFromIterable(this, context, iterable, iterator_fn, &raw mut values);
        GrowableFixedArray::ToJSArray(&raw mut values, context)
    }

    pub unsafe fn IterableToFixedArray(
        this: *mut Self,
        context: TNode_Context,
        iterable: TNode_JSAny,
        iterator_fn: TNode_Object,
    ) -> TNode_FixedArray {
        let mut values = rt::room!(GrowableFixedArray);
        GrowableFixedArray::ctor(&raw mut values, CodeAssembler::state(&raw mut (*this).base.base_CodeAssembler));
        let _values = rt::guard(&raw mut values);
        Self::FillFixedArrayFromIterable(this, context, iterable, iterator_fn, &raw mut values);
        let new_array = GrowableFixedArray::ToFixedArray(&raw mut values);
        new_array
    }

    pub unsafe fn FillFixedArrayFromIterable(
        this: *mut Self,
        context: TNode_Context,
        iterable: TNode_JSAny,
        iterator_fn: TNode_Object,
        mut values: *mut GrowableFixedArray,
    ) {
        // 3. Let next be true. (handled by Iterate)
        // 4. Repeat, while next is not false (handled by Iterate)
        {
            rt::large_temp!(t_1, __Cr_function_fn_b4b16);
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
                initializer_list_CodeAssemblerVariable_ptr {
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
    pub unsafe fn call(this: *const Self, value: TNode_Object) {
        //   ii. Append nextValue to the end of the List values.
        GrowableFixedArray::Push(*(*this).values, value);
    }
}

impl Generate {
    pub unsafe fn IterableToList(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(IterableToListAssembler);
        IterableToListAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"IterableToList".as_ptr(),
            c"../../src/builtins/builtins-iterator-gen.cc".as_ptr(),
            265,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::IterableToList);
        IterableToListAssembler::GenerateIterableToListImpl(&raw mut assembler);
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
            TNode_Object::new_JSArray(IteratorBuiltinsAssembler::IterableToList(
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
        index: IterableToListDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: IterableToListDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSAny(
        this: *mut Self,
        index: IterableToListDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_JSAny {
        CodeAssembler::Parameter_JSAny(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { IteratorBuiltinsAssembler::dtor(this as *mut IteratorBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn IterableToFixedArray(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(IterableToFixedArrayAssembler);
        IterableToFixedArrayAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"IterableToFixedArray".as_ptr(),
            c"../../src/builtins/builtins-iterator-gen.cc".as_ptr(),
            273,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::IterableToFixedArray);
        IterableToFixedArrayAssembler::GenerateIterableToFixedArrayImpl(&raw mut assembler);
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
            TNode_Object::new_FixedArray(IteratorBuiltinsAssembler::IterableToFixedArray(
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
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: IterableToFixedArrayDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSAny(
        this: *mut Self,
        index: IterableToFixedArrayDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_JSAny {
        CodeAssembler::Parameter_JSAny(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { IteratorBuiltinsAssembler::dtor(this as *mut IteratorBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn IterableToFixedArrayForWasm(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(IterableToFixedArrayForWasmAssembler);
        IterableToFixedArrayForWasmAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"IterableToFixedArrayForWasm".as_ptr(),
            c"../../src/builtins/builtins-iterator-gen.cc".as_ptr(),
            282,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::IterableToFixedArrayForWasm);
        IterableToFixedArrayForWasmAssembler::GenerateIterableToFixedArrayForWasmImpl(&raw mut assembler);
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
        let iterator_fn = TNode_Object::new_JSAny(IteratorBuiltinsAssembler::GetIteratorMethod(
            this as *mut IteratorBuiltinsAssembler,
            context,
            iterable,
        ));
        let mut values = rt::room!(GrowableFixedArray);
        GrowableFixedArray::ctor(&raw mut values, CodeAssembler::state(&raw mut (*this).base.base.base_CodeAssembler));
        let _values = rt::guard(&raw mut values);
        let mut done = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut done,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _done = rt::guard(&raw mut done);
        IteratorBuiltinsAssembler::FillFixedArrayFromIterable(
            this as *mut IteratorBuiltinsAssembler,
            context,
            iterable,
            iterator_fn,
            &raw mut values,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::WordEqual(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_WordT::new_IntPtrT(CodeStubAssembler::PositiveSmiUntag(
                    &raw mut (*this).base.base,
                    expected_length,
                )),
                TNode_WordT::new_IntPtrT(TypedCodeAssemblerVariable_IntPtrT::value(GrowableFixedArray::var_length(
                    &raw mut values,
                ))),
            )),
            &raw mut done,
            goto_hint::kNone,
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssembler::CallRuntime_Object_TNode_Smi(
                &raw mut (*this).base.base.base_CodeAssembler,
                Runtime::kThrowTypeError,
                TNode_Object::new_Context(context),
                CodeAssembler::SmiConstant_MessageTemplate(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    message_template::kWasmTrapMultiReturnLengthMismatch,
                ),
            ),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut done);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_Object::new_FixedArray(TypedCodeAssemblerVariable_FixedArray::value(GrowableFixedArray::var_array(
                &raw mut values,
            ))),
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
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Smi(
        this: *mut Self,
        index: IterableToFixedArrayForWasmDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Smi {
        CodeAssembler::Parameter_Smi(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSAny(
        this: *mut Self,
        index: IterableToFixedArrayForWasmDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_JSAny {
        CodeAssembler::Parameter_JSAny(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { IteratorBuiltinsAssembler::dtor(this as *mut IteratorBuiltinsAssembler); }
}

impl IteratorBuiltinsAssembler {
    pub unsafe fn StringListFromIterable(
        this: *mut Self,
        mut context: TNode_Context,
        iterable: TNode_JSAny,
    ) -> TNode_FixedArray {
        let mut done = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut done,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _done = rt::guard(&raw mut done);
        let mut list = rt::room!(GrowableFixedArray);
        GrowableFixedArray::ctor(&raw mut list, CodeAssembler::state(&raw mut (*this).base.base_CodeAssembler));
        let _list = rt::guard(&raw mut list);
        // 1. If iterable is undefined, then
        //   a. Return a new empty List.
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsUndefined(
                this as *mut CodeStubAssembler,
                TNode_Object::new_JSAny(iterable),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_26a70.p() }),
            )),
            &raw mut done,
            goto_hint::kNone,
        );
        // 4. Let next be true (handled by Iterate).
        // 5. Repeat, while next is not false (handled by Iterate).
        {
            rt::large_temp!(t_1, __Cr_function_fn_b4b16);
            Self::Iterate(
                this,
                context,
                iterable,
                {
                    __Cr_function_fn_b4b16::__Cr_ctor_Lambda_void_Lambda_647_56b34(
                        t_1.p(),
                        IteratorBuiltinsAssembler_StringListFromIterable_Lambda {
                            this_: this,
                            list: &raw mut list,
                            context: &raw mut context,
                        },
                    );
                    t_1.live()
                },
                initializer_list_CodeAssemblerVariable_ptr {
                    __begin_: &[
                        GrowableFixedArray::var_array(&raw mut list) as *mut CodeAssemblerVariable,
                        GrowableFixedArray::var_length(&raw mut list) as *mut CodeAssemblerVariable,
                        GrowableFixedArray::var_capacity(&raw mut list) as *mut CodeAssemblerVariable,
                    ] as *const [*mut CodeAssemblerVariable; 3]
                        as *const *mut CodeAssemblerVariable,
                    __size_: 3,
                },
            );
        }
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut done);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut done);
        // 6. Return list.
        GrowableFixedArray::ToFixedArray(&raw mut list)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratorBuiltinsAssembler_StringListFromIterable_Lambda {
    pub this_: *mut IteratorBuiltinsAssembler,
    //   iii. Append nextValue to the end of the List list.
    pub list: *mut GrowableFixedArray,
    pub context: *mut TNode_Context,
}

impl IteratorBuiltinsAssembler_StringListFromIterable_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, next_value: TNode_Object) {
        //   ii. If Type(nextValue) is not String, then
        let mut if_isnotstringtype = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_isnotstringtype,
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _if_isnotstringtype = rt::guard(&raw mut if_isnotstringtype);
        let mut loop_body_end = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut loop_body_end,
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _loop_body_end = rt::guard(&raw mut loop_body_end);
        CodeAssembler::GotoIf(
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                (*this).this_ as *mut CodeStubAssembler,
                TNode_MaybeObject::new_Object(next_value),
            )),
            &raw mut if_isnotstringtype,
            goto_hint::kNone,
        );
        let next_value_type = CodeStubAssembler::LoadInstanceType(
            (*this).this_ as *mut CodeStubAssembler,
            CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_Object(
                &raw mut (*(*this).this_).base.base_CodeAssembler,
                next_value,
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::GotoIfNot(
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsStringInstanceType(
                (*this).this_ as *mut CodeStubAssembler,
                TNode_Int32T::new_Uint16T(next_value_type),
            )),
            &raw mut if_isnotstringtype,
            goto_hint::kNone,
        );
        //   iii. Append nextValue to the end of the List list.
        GrowableFixedArray::Push((*this).list, next_value);
        CodeAssembler::Goto(&raw mut (*(*this).this_).base.base_CodeAssembler, &raw mut loop_body_end);
        CodeStubAssembler::Bind((*this).this_ as *mut CodeStubAssembler, &raw mut if_isnotstringtype);
        CodeAssembler::CallRuntime_Object_TNode_Smi_TNode_Object(
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            Runtime::kThrowTypeError,
            TNode_Object::new_Context(*(*this).context),
            CodeAssembler::SmiConstant_MessageTemplate(
                &raw mut (*(*this).this_).base.base_CodeAssembler,
                message_template::kIterableYieldedNonString,
            ),
            next_value,
        );
        // 2. Return ? IteratorClose(iteratorRecord, error). (handled by
        // Iterate).
        CodeAssembler::Unreachable(&raw mut (*(*this).this_).base.base_CodeAssembler);
        CodeStubAssembler::Bind((*this).this_ as *mut CodeStubAssembler, &raw mut loop_body_end);
    }
}

impl Generate {
    pub unsafe fn StringListFromIterable(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(StringListFromIterableAssembler);
        StringListFromIterableAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"StringListFromIterable".as_ptr(),
            c"../../src/builtins/builtins-iterator-gen.cc".as_ptr(),
            363,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::StringListFromIterable);
        StringListFromIterableAssembler::GenerateStringListFromIterableImpl(&raw mut assembler);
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
            TNode_Object::new_FixedArray(IteratorBuiltinsAssembler::StringListFromIterable(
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
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSAny(
        this: *mut Self,
        index: StringListFromIterableDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_JSAny {
        CodeAssembler::Parameter_JSAny(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        IteratorBuiltinsAssembler::ctor(this as *mut IteratorBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { IteratorBuiltinsAssembler::dtor(this as *mut IteratorBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn IterableToListMayPreserveHoles(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(IterableToListMayPreserveHolesAssembler);
        IterableToListMayPreserveHolesAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"IterableToListMayPreserveHoles".as_ptr(),
            c"../../src/builtins/builtins-iterator-gen.cc".as_ptr(),
            380,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::IterableToListMayPreserveHoles);
        IterableToListMayPreserveHolesAssembler::GenerateIterableToListMayPreserveHolesImpl(&raw mut assembler);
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
        let mut slow_path = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut slow_path,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _slow_path = rt::guard(&raw mut slow_path);
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(TorqueGeneratedExportedMacrosAssembler::IsFastJSArrayWithNoCustomIteration(
                &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
                context,
                iterable,
            )),
            &raw mut slow_path,
            goto_hint::kNone,
        );
        // The fast path will copy holes to the new array.
        CodeAssembler::TailCallBuiltin_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            builtin::CloneFastJSArray,
            TNode_Object::new_Context(context),
            iterable,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut slow_path);
        CodeAssembler::TailCallBuiltin_TNode_Object_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            builtin::IterableToList,
            TNode_Object::new_Context(context),
            iterable,
            iterator_fn,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        IteratorBuiltinsAssembler::ctor(this as *mut IteratorBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: IterableToListMayPreserveHolesDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: IterableToListMayPreserveHolesDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { IteratorBuiltinsAssembler::dtor(this as *mut IteratorBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn IterableToListConvertHoles(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(IterableToListConvertHolesAssembler);
        IterableToListConvertHolesAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"IterableToListConvertHoles".as_ptr(),
            c"../../src/builtins/builtins-iterator-gen.cc".as_ptr(),
            403,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::IterableToListConvertHoles);
        IterableToListConvertHolesAssembler::GenerateIterableToListConvertHolesImpl(&raw mut assembler);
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
        let mut slow_path = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut slow_path,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _slow_path = rt::guard(&raw mut slow_path);
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(TorqueGeneratedExportedMacrosAssembler::IsFastJSArrayWithNoCustomIteration(
                &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
                context,
                iterable,
            )),
            &raw mut slow_path,
            goto_hint::kNone,
        );
        // The fast path will convert holes to undefined values in the new array.
        CodeAssembler::TailCallBuiltin_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            builtin::CloneFastJSArrayFillingHoles,
            TNode_Object::new_Context(context),
            iterable,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut slow_path);
        CodeAssembler::TailCallBuiltin_TNode_Object_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            builtin::IterableToList,
            TNode_Object::new_Context(context),
            iterable,
            iterator_fn,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        IteratorBuiltinsAssembler::ctor(this as *mut IteratorBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: IterableToListConvertHolesDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: IterableToListConvertHolesDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { IteratorBuiltinsAssembler::dtor(this as *mut IteratorBuiltinsAssembler); }
}

impl IteratorBuiltinsAssembler {
    pub unsafe fn FastIterableToList_TypedCodeAssemblerVariable_JSArray_ptr(
        this: *mut Self,
        context: TNode_Context,
        maybe_iterable: TNode_JSAny,
        var_result: *mut TypedCodeAssemblerVariable_JSArray,
        slow: *mut CodeAssemblerLabel,
    ) {
        let mut done = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut done,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _done = rt::guard(&raw mut done);
        CodeStubAssembler::GotoIfForceSlowPath(this as *mut CodeStubAssembler, slow);
        // Always call the `next()` builtins when the debugger is
        // active, to ensure we capture side-effects correctly.
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsDebugActive(this as *mut CodeStubAssembler)),
            slow,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                this as *mut CodeStubAssembler,
                TNode_MaybeObject::new_JSAny(maybe_iterable),
            )),
            slow,
            goto_hint::kNone,
        );
        let iterable =
            CodeAssembler_CheckedNode_JSAny_1::to_TNode_JSAnyNotSmi_JSAnyNotSmi(&mut CodeAssembler::Cast_JSAny(
                &raw mut (*this).base.base_CodeAssembler,
                maybe_iterable,
                rt::EMPTY.as_ptr(),
            ));
        // Check FastJSArrayForReadWithNoCustomIteration case.
        {
            let mut check_next = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut check_next,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _check_next = rt::guard(&raw mut check_next);
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(
                    TorqueGeneratedExportedMacrosAssembler::IsFastJSArrayForReadWithNoCustomIteration(
                        &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                        context,
                        TNode_Object::new_JSAnyNotSmi(iterable),
                    ),
                ),
                &raw mut check_next,
                goto_hint::kNone,
            );
            // Fast path for fast JSArray.
            TypedCodeAssemblerVariable_JSArray::op_assign(
                var_result,
                CodeAssembler_CheckedNode_Object_1::to_TNode_JSArray_JSArray(&mut CodeAssembler::Cast_Object(
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssembler::CallBuiltin_Object_TNode_JSAnyNotSmi(
                        &raw mut (*this).base.base_CodeAssembler,
                        builtin::CloneFastJSArrayFillingHoles,
                        TNode_Object::new_Context(context),
                        iterable,
                    ),
                    rt::EMPTY.as_ptr(),
                )),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut done);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut check_next);
        }
        // Check StringPrimitiveWithNoCustomIteration case.
        {
            let mut if_fast = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut if_fast,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_fast = rt::guard(&raw mut if_fast);
            let mut check_next = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut check_next,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _check_next_2 = rt::guard(&raw mut check_next);
            let mut string_assembler = rt::room!(StringBuiltinsAssembler);
            StringBuiltinsAssembler::ctor(
                &raw mut string_assembler,
                CodeAssembler::state(&raw mut (*this).base.base_CodeAssembler),
            );
            let _string_assembler = rt::guard(&raw mut string_assembler);
            StringBuiltinsAssembler::BranchIfStringPrimitiveWithNoCustomIteration(
                &raw mut string_assembler,
                iterable,
                &raw mut if_fast,
                &raw mut check_next,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_fast);
            let length = CodeStubAssembler::LoadStringLengthAsWord32(
                this as *mut CodeStubAssembler,
                CodeAssembler_CheckedNode_JSAnyNotSmi_1::to_TNode_String__String_(
                    &mut CodeAssembler::Cast_JSAnyNotSmi(
                        &raw mut (*this).base.base_CodeAssembler,
                        iterable,
                        rt::EMPTY.as_ptr(),
                    ),
                ),
            );
            // Use string length as conservative approximation of number of
            // codepoints.
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::Uint32GreaterThan(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_Word32T::new_Uint32T(length),
                    TNode_Word32T::new_Uint32T(CodeAssembler::Uint32Constant(
                        &raw mut (*this).base.base_CodeAssembler,
                        JSArray::kMaxFastArrayLength,
                    )),
                )),
                slow,
                goto_hint::kNone,
            );
            TypedCodeAssemblerVariable_JSArray::op_assign(
                var_result,
                CodeAssembler_CheckedNode_Object_1::to_TNode_JSArray_JSArray(&mut CodeAssembler::Cast_Object(
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssembler::CallBuiltin_Object_TNode_JSAnyNotSmi(
                        &raw mut (*this).base.base_CodeAssembler,
                        builtin::StringToList,
                        TNode_Object::new_Context(context),
                        iterable,
                    ),
                    rt::EMPTY.as_ptr(),
                )),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut done);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut check_next);
        }
        // Check FastIterableToListInterceptor case.
        {
            let mut if_fast = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut if_fast,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_fast_2 = rt::guard(&raw mut if_fast);
            let mut check_next = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut check_next,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _check_next_3 = rt::guard(&raw mut check_next);
            CodeStubAssembler::BranchIfFastIterableToListInterceptor(
                this as *mut CodeStubAssembler,
                iterable,
                &raw mut if_fast,
                &raw mut check_next,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_fast);
            let result = CodeAssembler::CallRuntime_Object_TNode_JSAnyNotSmi(
                &raw mut (*this).base.base_CodeAssembler,
                Runtime::kIterableToListWithInterceptor,
                TNode_Object::new_Context(context),
                iterable,
            );
            TypedCodeAssemblerVariable_JSArray::op_assign(
                var_result,
                CodeAssembler_CheckedNode_Object_1::to_TNode_JSArray_JSArray(&mut CodeAssembler::Cast_Object(
                    &raw mut (*this).base.base_CodeAssembler,
                    result,
                    rt::EMPTY.as_ptr(),
                )),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut done);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut check_next);
        }
        // Check IterableWithOriginalKeyOrValueMapIterator case.
        {
            let mut if_fast = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut if_fast,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_fast_3 = rt::guard(&raw mut if_fast);
            let mut check_next = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut check_next,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _check_next_4 = rt::guard(&raw mut check_next);
            BranchIfIterableWithOriginalKeyOrValueMapIterator(
                CodeAssembler::state(&raw mut (*this).base.base_CodeAssembler),
                TNode_Object::new_JSAnyNotSmi(iterable),
                context,
                &raw mut if_fast,
                &raw mut check_next,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_fast);
            TypedCodeAssemblerVariable_JSArray::op_assign(
                var_result,
                CodeAssembler_CheckedNode_Object_1::to_TNode_JSArray_JSArray(&mut CodeAssembler::Cast_Object(
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssembler::CallBuiltin_Object_TNode_JSAnyNotSmi(
                        &raw mut (*this).base.base_CodeAssembler,
                        builtin::MapIteratorToList,
                        TNode_Object::new_Context(context),
                        iterable,
                    ),
                    rt::EMPTY.as_ptr(),
                )),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut done);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut check_next);
        }
        // Check IterableWithOriginalValueSetIterator case.
        {
            let mut if_fast = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut if_fast,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_fast_4 = rt::guard(&raw mut if_fast);
            let mut check_next = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut check_next,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _check_next_5 = rt::guard(&raw mut check_next);
            BranchIfIterableWithOriginalValueSetIterator(
                CodeAssembler::state(&raw mut (*this).base.base_CodeAssembler),
                TNode_Object::new_JSAnyNotSmi(iterable),
                context,
                &raw mut if_fast,
                &raw mut check_next,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_fast);
            TypedCodeAssemblerVariable_JSArray::op_assign(
                var_result,
                CodeAssembler_CheckedNode_Object_1::to_TNode_JSArray_JSArray(&mut CodeAssembler::Cast_Object(
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssembler::CallBuiltin_Object_TNode_JSAnyNotSmi(
                        &raw mut (*this).base.base_CodeAssembler,
                        builtin::SetOrSetIteratorToList,
                        TNode_Object::new_Context(context),
                        iterable,
                    ),
                    rt::EMPTY.as_ptr(),
                )),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut done);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut check_next);
        }
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, slow);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut done);
    }

    pub unsafe fn FastIterableToList(
        this: *mut Self,
        context: TNode_Context,
        iterable: TNode_JSAny,
        slow: *mut CodeAssemblerLabel,
    ) -> TNode_JSArray {
        let mut var_fast_result = rt::room!(TypedCodeAssemblerVariable_JSArray);
        TypedCodeAssemblerVariable_JSArray::ctor(&raw mut var_fast_result, &raw mut (*this).base.base_CodeAssembler);
        let _var_fast_result = rt::guard(&raw mut var_fast_result);
        Self::FastIterableToList_TypedCodeAssemblerVariable_JSArray_ptr(
            this,
            context,
            iterable,
            &raw mut var_fast_result,
            slow,
        );
        TypedCodeAssemblerVariable_JSArray::value(&raw const var_fast_result)
    }
}

impl Generate {
    pub unsafe fn IterableToListWithSymbolLookup(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(IterableToListWithSymbolLookupAssembler);
        IterableToListWithSymbolLookupAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"IterableToListWithSymbolLookup".as_ptr(),
            c"../../src/builtins/builtins-iterator-gen.cc".as_ptr(),
            536,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::IterableToListWithSymbolLookup);
        IterableToListWithSymbolLookupAssembler::GenerateIterableToListWithSymbolLookupImpl(&raw mut assembler);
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
        let mut slow_path = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut slow_path,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _slow_path = rt::guard(&raw mut slow_path);
        CodeStubAssembler::GotoIfForceSlowPath(&raw mut (*this).base.base, &raw mut slow_path);
        let mut var_result = rt::room!(TypedCodeAssemblerVariable_JSArray);
        TypedCodeAssemblerVariable_JSArray::ctor(&raw mut var_result, &raw mut (*this).base.base.base_CodeAssembler);
        let _var_result = rt::guard(&raw mut var_result);
        IteratorBuiltinsAssembler::FastIterableToList_TypedCodeAssemblerVariable_JSArray_ptr(
            this as *mut IteratorBuiltinsAssembler,
            context,
            iterable,
            &raw mut var_result,
            &raw mut slow_path,
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_Object::new_JSArray(TypedCodeAssemblerVariable_JSArray::value(&raw const var_result)),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut slow_path);
        let iterator_fn = TNode_Object::new_JSAny(IteratorBuiltinsAssembler::GetIteratorMethod(
            this as *mut IteratorBuiltinsAssembler,
            context,
            iterable,
        ));
        CodeAssembler::TailCallBuiltin_TNode_JSAny_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            builtin::IterableToList,
            TNode_Object::new_Context(context),
            iterable,
            iterator_fn,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        IteratorBuiltinsAssembler::ctor(this as *mut IteratorBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: IterableToListWithSymbolLookupDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSAny(
        this: *mut Self,
        index: IterableToListWithSymbolLookupDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_JSAny {
        CodeAssembler::Parameter_JSAny(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { IteratorBuiltinsAssembler::dtor(this as *mut IteratorBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn GetIteratorWithFeedbackLazyDeoptContinuation(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(GetIteratorWithFeedbackLazyDeoptContinuationAssembler);
        GetIteratorWithFeedbackLazyDeoptContinuationAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"GetIteratorWithFeedbackLazyDeoptContinuation".as_ptr(),
            c"../../src/builtins/builtins-iterator-gen.cc".as_ptr(),
            556,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            &raw mut assembler.base.base,
            builtin::GetIteratorWithFeedbackLazyDeoptContinuation,
        );
        GetIteratorWithFeedbackLazyDeoptContinuationAssembler::GenerateGetIteratorWithFeedbackLazyDeoptContinuationImpl(
            &raw mut assembler,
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
        let result = CodeAssembler::CallBuiltin_Object_9dd3(
            &raw mut (*this).base.base.base_CodeAssembler,
            builtin::CallIteratorWithFeedback,
            TNode_Object::new_Context(context),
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
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_FeedbackVector(
        this: *mut Self,
        index: GetIteratorStackParameterDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_FeedbackVector {
        CodeAssembler::Parameter_FeedbackVector(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: GetIteratorStackParameterDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Smi(
        this: *mut Self,
        index: GetIteratorStackParameterDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Smi {
        CodeAssembler::Parameter_Smi(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { IteratorBuiltinsAssembler::dtor(this as *mut IteratorBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn CallIteratorWithFeedbackLazyDeoptContinuation(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(CallIteratorWithFeedbackLazyDeoptContinuationAssembler);
        CallIteratorWithFeedbackLazyDeoptContinuationAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"CallIteratorWithFeedbackLazyDeoptContinuation".as_ptr(),
            c"../../src/builtins/builtins-iterator-gen.cc".as_ptr(),
            572,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            &raw mut assembler.base.base,
            builtin::CallIteratorWithFeedbackLazyDeoptContinuation,
        );
        CallIteratorWithFeedbackLazyDeoptContinuationAssembler::GenerateCallIteratorWithFeedbackLazyDeoptContinuationImpl(&raw mut assembler);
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
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: SingleParameterOnStackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { IteratorBuiltinsAssembler::dtor(this as *mut IteratorBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn ForOfNextResultDeoptContinuation(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(ForOfNextResultDeoptContinuationAssembler);
        ForOfNextResultDeoptContinuationAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ForOfNextResultDeoptContinuation".as_ptr(),
            c"../../src/builtins/builtins-iterator-gen.cc".as_ptr(),
            581,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::ForOfNextResultDeoptContinuation);
        ForOfNextResultDeoptContinuationAssembler::GenerateForOfNextResultDeoptContinuationImpl(&raw mut assembler);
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
        let mut is_jsreceiver = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut is_jsreceiver,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _is_jsreceiver = rt::guard(&raw mut is_jsreceiver);
        let mut if_notjsreceiver = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_notjsreceiver,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _if_notjsreceiver = rt::guard(&raw mut if_notjsreceiver);
        CodeStubAssembler::BranchIfJSReceiver(
            &raw mut (*this).base.base,
            result_object,
            &raw mut is_jsreceiver,
            &raw mut if_notjsreceiver,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut is_jsreceiver);
        let var_done = TNode_Object::new_JSAny(CodeStubAssembler::GetProperty(
            &raw mut (*this).base.base,
            context,
            CodeAssembler_CheckedNode_Object_1::to_TNode_JSAny_JSAny(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base.base_CodeAssembler,
                result_object,
                rt::EMPTY.as_ptr(),
            )),
            Handle_Name::new_InternalizedString(FactoryBase_Factory::done_string(CodeAssembler::factory(
                &raw const (*this).base.base.base_CodeAssembler,
            )
                as *mut FactoryBase_Factory)),
        ));
        let mut if_done = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_done,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_done = rt::guard(&raw mut if_done);
        let mut if_not_done = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_not_done,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_not_done = rt::guard(&raw mut if_not_done);
        CodeStubAssembler::BranchIfToBooleanIsTrue(
            &raw mut (*this).base.base,
            var_done,
            &raw mut if_done,
            &raw mut if_not_done,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut if_done);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_Object::new_ReadOnly_TheHole(CodeStubAssembler::TheHoleConstant(&raw mut (*this).base.base)),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut if_not_done);
        let value = TNode_Object::new_JSAny(CodeStubAssembler::GetProperty(
            &raw mut (*this).base.base,
            context,
            CodeAssembler_CheckedNode_Object_1::to_TNode_JSAny_JSAny(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base.base_CodeAssembler,
                result_object,
                rt::EMPTY.as_ptr(),
            )),
            Handle_Name::new_InternalizedString(FactoryBase_Factory::value_string(CodeAssembler::factory(
                &raw const (*this).base.base.base_CodeAssembler,
            )
                as *mut FactoryBase_Factory)),
        ));
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base.base_CodeAssembler, value);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut if_notjsreceiver);
        CodeAssembler::CallRuntime_Object_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            Runtime::kThrowIteratorResultNotAnObject,
            TNode_Object::new_Context(context),
            result_object,
        );
        CodeAssembler::Unreachable(&raw mut (*this).base.base.base_CodeAssembler);
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: ForOfNextResultDeoptContinuationDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: ForOfNextResultDeoptContinuationDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { IteratorBuiltinsAssembler::dtor(this as *mut IteratorBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn ForOfNextLoadDoneLazyDeoptContinuation(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(ForOfNextLoadDoneLazyDeoptContinuationAssembler);
        ForOfNextLoadDoneLazyDeoptContinuationAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ForOfNextLoadDoneLazyDeoptContinuation".as_ptr(),
            c"../../src/builtins/builtins-iterator-gen.cc".as_ptr(),
            612,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            &raw mut assembler.base.base,
            builtin::ForOfNextLoadDoneLazyDeoptContinuation,
        );
        ForOfNextLoadDoneLazyDeoptContinuationAssembler::GenerateForOfNextLoadDoneLazyDeoptContinuationImpl(
            &raw mut assembler,
        );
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
        let mut if_done = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_done,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_done = rt::guard(&raw mut if_done);
        let mut if_not_done = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_not_done,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_not_done = rt::guard(&raw mut if_not_done);
        CodeStubAssembler::BranchIfToBooleanIsTrue(
            &raw mut (*this).base.base,
            done,
            &raw mut if_done,
            &raw mut if_not_done,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut if_done);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_Object::new_ReadOnly_TheHole(CodeStubAssembler::TheHoleConstant(&raw mut (*this).base.base)),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut if_not_done);
        let value = TNode_Object::new_JSAny(CodeStubAssembler::GetProperty(
            &raw mut (*this).base.base,
            context,
            CodeAssembler_CheckedNode_Object_1::to_TNode_JSAny_JSAny(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base.base_CodeAssembler,
                result_object,
                rt::EMPTY.as_ptr(),
            )),
            Handle_Name::new_InternalizedString(FactoryBase_Factory::value_string(CodeAssembler::factory(
                &raw const (*this).base.base.base_CodeAssembler,
            )
                as *mut FactoryBase_Factory)),
        ));
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base.base_CodeAssembler, value);
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: ForOfNextLoadDoneLazyDeoptContinuationDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: ForOfNextLoadDoneLazyDeoptContinuationDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { IteratorBuiltinsAssembler::dtor(this as *mut IteratorBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn ForOfNextLoadValueEagerDeoptContinuation(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(ForOfNextLoadValueEagerDeoptContinuationAssembler);
        ForOfNextLoadValueEagerDeoptContinuationAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ForOfNextLoadValueEagerDeoptContinuation".as_ptr(),
            c"../../src/builtins/builtins-iterator-gen.cc".as_ptr(),
            634,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            &raw mut assembler.base.base,
            builtin::ForOfNextLoadValueEagerDeoptContinuation,
        );
        ForOfNextLoadValueEagerDeoptContinuationAssembler::GenerateForOfNextLoadValueEagerDeoptContinuationImpl(
            &raw mut assembler,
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
        let value = TNode_Object::new_JSAny(CodeStubAssembler::GetProperty(
            &raw mut (*this).base.base,
            context,
            CodeAssembler_CheckedNode_Object_1::to_TNode_JSAny_JSAny(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base.base_CodeAssembler,
                result_object,
                rt::EMPTY.as_ptr(),
            )),
            Handle_Name::new_InternalizedString(FactoryBase_Factory::value_string(CodeAssembler::factory(
                &raw const (*this).base.base.base_CodeAssembler,
            )
                as *mut FactoryBase_Factory)),
        ));
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base.base_CodeAssembler, value);
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: ForOfNextLoadValueEagerDeoptContinuationDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: ForOfNextLoadValueEagerDeoptContinuationDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { IteratorBuiltinsAssembler::dtor(this as *mut IteratorBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn ForOfNextLoadValueLazyDeoptContinuation(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(ForOfNextLoadValueLazyDeoptContinuationAssembler);
        ForOfNextLoadValueLazyDeoptContinuationAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"ForOfNextLoadValueLazyDeoptContinuation".as_ptr(),
            c"../../src/builtins/builtins-iterator-gen.cc".as_ptr(),
            644,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            &raw mut assembler.base.base,
            builtin::ForOfNextLoadValueLazyDeoptContinuation,
        );
        ForOfNextLoadValueLazyDeoptContinuationAssembler::GenerateForOfNextLoadValueLazyDeoptContinuationImpl(
            &raw mut assembler,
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
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { IteratorBuiltinsAssembler::dtor(this as *mut IteratorBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn IterableToFixedArrayWithSymbolLookupSlow(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(IterableToFixedArrayWithSymbolLookupSlowAssembler);
        IterableToFixedArrayWithSymbolLookupSlowAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"IterableToFixedArrayWithSymbolLookupSlow".as_ptr(),
            c"../../src/builtins/builtins-iterator-gen.cc".as_ptr(),
            652,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            &raw mut assembler.base.base,
            builtin::IterableToFixedArrayWithSymbolLookupSlow,
        );
        IterableToFixedArrayWithSymbolLookupSlowAssembler::GenerateIterableToFixedArrayWithSymbolLookupSlowImpl(
            &raw mut assembler,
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
        let iterator_fn = TNode_Object::new_JSAny(IteratorBuiltinsAssembler::GetIteratorMethod(
            this as *mut IteratorBuiltinsAssembler,
            context,
            iterable,
        ));
        CodeAssembler::TailCallBuiltin_TNode_JSAny_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            builtin::IterableToFixedArray,
            TNode_Object::new_Context(context),
            iterable,
            iterator_fn,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        IteratorBuiltinsAssembler::ctor(this as *mut IteratorBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: IterableToFixedArrayWithSymbolLookupSlowDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSAny(
        this: *mut Self,
        index: IterableToFixedArrayWithSymbolLookupSlowDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_JSAny {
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
        context: TNode_Context,
        iterator: *const TorqueStructIteratorRecord,
        fast_iterator_result_map: optional_TNode_Map,
        if_done: *mut CodeAssemblerLabel,
    ) -> TNode_JSReceiver {
        Self::IteratorStep(this, context, iterator, if_done, fast_iterator_result_map)
    }

    #[inline]
    pub unsafe fn IteratorComplete_optional_TNode_Map(
        this: *mut Self,
        context: TNode_Context,
        iterator: TNode_JSAnyNotSmi,
        fast_iterator_result_map: optional_TNode_Map,
        if_done: *mut CodeAssemblerLabel,
    ) {
        Self::IteratorComplete(this, context, iterator, if_done, fast_iterator_result_map);
    }
}
