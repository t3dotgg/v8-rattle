// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-iterator-gen.cc, src/builtins/builtins-iterator-gen.h

use crate::builtin_definitions::builtin;
use crate::gen_::torque_generated::csa_types::TorqueStructIteratorRecord;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::functional::{__policy_storage, function, function_3};
use crate::lib::initializer_list::initializer_list;
use crate::lib::optional::{NULLOPT, optional_3};
use crate::lib::source_location::source_location;
use crate::src::builtins::builtins::Generate;
use crate::src::builtins::builtins_array_gen::Parameter;
use crate::src::builtins::builtins_collections_gen::{
    branch_if_iterable_with_original_key_or_value_map_iterator, branch_if_iterable_with_original_value_set_iterator,
};
use crate::src::builtins::builtins_string_gen::StringBuiltinsAssembler;
use crate::src::builtins::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_1030_VALUE, SOURCE_LOCATION_IMPL_104_VALUE, SOURCE_LOCATION_IMPL_1088_VALUE,
    SOURCE_LOCATION_IMPL_10_VALUE, SOURCE_LOCATION_IMPL_1144_VALUE, SOURCE_LOCATION_IMPL_1158_VALUE,
    SOURCE_LOCATION_IMPL_1166_VALUE, SOURCE_LOCATION_IMPL_1204_VALUE, SOURCE_LOCATION_IMPL_1271_VALUE,
    SOURCE_LOCATION_IMPL_1279_VALUE, SOURCE_LOCATION_IMPL_1645_VALUE, SOURCE_LOCATION_IMPL_167_VALUE,
    SOURCE_LOCATION_IMPL_1709_VALUE, SOURCE_LOCATION_IMPL_1825_VALUE, SOURCE_LOCATION_IMPL_1878_VALUE,
    SOURCE_LOCATION_IMPL_1881_VALUE, SOURCE_LOCATION_IMPL_1901_VALUE, SOURCE_LOCATION_IMPL_1930_VALUE,
    SOURCE_LOCATION_IMPL_1982_VALUE, SOURCE_LOCATION_IMPL_2002_VALUE, SOURCE_LOCATION_IMPL_2007_VALUE,
    SOURCE_LOCATION_IMPL_2024_VALUE, SOURCE_LOCATION_IMPL_2065_VALUE, SOURCE_LOCATION_IMPL_2089_VALUE,
    SOURCE_LOCATION_IMPL_247_VALUE, SOURCE_LOCATION_IMPL_256_VALUE, SOURCE_LOCATION_IMPL_300_VALUE,
    SOURCE_LOCATION_IMPL_469_VALUE, SOURCE_LOCATION_IMPL_46_VALUE, SOURCE_LOCATION_IMPL_499_VALUE,
    SOURCE_LOCATION_IMPL_572_VALUE, SOURCE_LOCATION_IMPL_610_VALUE, SOURCE_LOCATION_IMPL_691_VALUE,
    SOURCE_LOCATION_IMPL_717_VALUE, SOURCE_LOCATION_IMPL_842_VALUE, SOURCE_LOCATION_IMPL_86_VALUE,
    SOURCE_LOCATION_IMPL_885_VALUE, SOURCE_LOCATION_IMPL_921_VALUE, SOURCE_LOCATION_IMPL_9_VALUE,
};
use crate::src::builtins::copies::src::codegen::tnode::PHI_MACHINE_REPRESENTATION_OF_JS_ARRAY;
use crate::src::builtins::growable_fixed_array_gen::GrowableFixedArray;
use crate::src::codegen::code_stub_assembler::CodeStubAssembler;
use crate::src::codegen::interface_descriptors::{
    ArrayIncludesHoleyDoublesDescriptorParameterIndices_43, ArrayIncludesHoleyDoublesDescriptorParameterIndices_44,
    ArrayIncludesHoleyDoublesDescriptorParameterIndices_45, ArrayIncludesHoleyDoublesDescriptorParameterIndices_46,
    ArrayIncludesHoleyDoublesDescriptorParameterIndices_47, ArrayIncludesHoleyDoublesDescriptorParameterIndices_61,
    ArrayIncludesHoleyDoublesDescriptorParameterIndices_62, ArrayIncludesHoleyDoublesDescriptorParameterIndices_66,
    ForOfNextLoadDoneLazyDeoptContinuationDescriptorParameterIndices,
    ForOfNextLoadValueEagerDeoptContinuationDescriptorParameterIndices,
    ForOfNextLoadValueLazyDeoptContinuationDescriptorParameterIndices,
    ForOfNextResultDeoptContinuationDescriptorParameterIndices, GetIteratorStackParameterDescriptorParameterIndices,
    SingleParameterOnStackDescriptorParameterIndices,
};
use crate::src::codegen::tnode::{BoolT, PHI_MACHINE_REPRESENTATION_OF_JS_ANY, PHI_MACHINE_REPRESENTATION_OF_OBJECT, TNode};
use crate::src::common::globals::{BranchHint, GotoHint};
use crate::src::common::message_template::MessageTemplate;
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerLabel, CodeAssemblerLabelType, CodeAssemblerState, CodeAssemblerVariable,
    ScopedExceptionHandler, TypedCodeAssemblerVariable, cast,
};
use crate::src::handles::handles::Handle_2;
use crate::src::objects::contexts::Context;
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_objects::{JSIteratorResult, JSReceiver};
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::union::{JSAny, JSAnyNotSmi};
use crate::src::runtime::runtime::FunctionId;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratorBuiltinsAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(IteratorBuiltinsAssembler, base: CodeStubAssembler);

impl IteratorBuiltinsAssembler {
    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn iterator_step(
        &self,
        context: TNode<Context>,
        iterator: Ptr<TorqueStructIteratorRecord>,
        fast_iterator_result_map: optional_3<TNode<Map>>,
        if_done: Ptr<CodeAssemblerLabel>,
    ) -> TNode<JSReceiver> {
        self.iterator_step_code_assembler_label(context, iterator, if_done, fast_iterator_result_map)
    }

    #[inline]
    pub unsafe fn iterator_complete(
        &self,
        context: TNode<Context>,
        iterator: TNode<JSAnyNotSmi>,
        fast_iterator_result_map: optional_3<TNode<Map>>,
        if_done: Ptr<CodeAssemblerLabel>,
    ) {
        self.iterator_complete_code_assembler_label(context, iterator, if_done, fast_iterator_result_map);
    }
}

impl rt::Destroy for IteratorBuiltinsAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut IteratorBuiltinsAssembler) { IteratorBuiltinsAssembler::destroy(&*this) }
}

impl IteratorBuiltinsAssembler {
    /// Returns object[Symbol.iterator].
    pub unsafe fn get_iterator_method(&self, context: TNode<Context>, object: TNode<JSAny>) -> TNode<JSAny> {
        self.get_property(context, object, Handle_2::from_handle(self.factory().iterator_symbol()))
    }

    /// https://tc39.es/ecma262/#sec-getiterator --- never used for
    /// @@asyncIterator.
    pub unsafe fn get_iterator(&self, context: TNode<Context>, object: TNode<JSAny>) -> TorqueStructIteratorRecord {
        let method = TNode::<Object>::from_t_node_js_any(self.get_iterator_method(context, object));
        self.get_iterator_with_method(context, object, method)
    }

    pub unsafe fn get_iterator_with_method(
        &self,
        context: TNode<Context>,
        object: TNode<JSAny>,
        method: TNode<Object>,
    ) -> TorqueStructIteratorRecord {
        rt::object!(
            if_not_callable =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            if_callable =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.goto_if(
            TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(method))),
            if_not_callable,
            GotoHint::None,
        );
        self.branch_integral_t(
            TNode::from_t_node(self.is_callable(cast!(self, method, Object, HeapObject))),
            if_callable,
            if_not_callable,
            BranchHint::None,
        );
        self.bind(if_not_callable);
        self.call_runtime_with_arg_2::<Object, JSAny>(
            FunctionId::ThrowIteratorError,
            TNode::from_t_node_context(context),
            object,
        );
        self.unreachable();
        self.bind(if_callable);
        let iterator = self.call_js_any_object(context, method, object);
        rt::object!(
            get_next = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_notobject =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        self.goto_if(
            TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_js_any(iterator))),
            if_notobject,
            GotoHint::None,
        );
        self.branch_integral_t(
            TNode::from_t_node(self.js_any_is_not_primitive(cast!(self, iterator, JSAny, HeapObject))),
            get_next,
            if_notobject,
            BranchHint::None,
        );
        self.bind(if_notobject);
        self.call_runtime::<Object>(FunctionId::ThrowSymbolIteratorInvalid, TNode::from_t_node_context(context));
        self.unreachable();
        self.bind(get_next);
        let next = self.get_property(context, iterator, Handle_2::from_handle(self.factory().next_string()));
        TorqueStructIteratorRecord { object: TNode::unchecked_cast(iterator.to_node_ptr()), next }
    }

    /// https://tc39.es/ecma262/#sec-iteratorstep
    /// If the iterator is done, goto {if_done}, otherwise returns an iterator
    /// result.
    /// `fast_iterator_result_map` refers to the map for the JSIteratorResult
    /// object, loaded from the native context.
    pub unsafe fn iterator_step_code_assembler_label(
        &self,
        context: TNode<Context>,
        iterator: Ptr<TorqueStructIteratorRecord>,
        if_done: Ptr<CodeAssemblerLabel>,
        fast_iterator_result_map: optional_3<TNode<Map>>,
    ) -> TNode<JSReceiver> {
        rt::dcheck!(!if_done.is_null());
        // iterator_step is used at the top of iterator loops, so check for stack
        // overflow and process pending interrupts here.
        self.perform_stack_check(context);
        // 1. a. Let result be ? Invoke(iterator, "next", « »).
        let result = self.call_js_any(context, iterator.next, iterator.object);
        // 3. If Type(result) is not Object, throw a TypeError exception.
        rt::object!(
            if_notobject =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            return_result =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.goto_if(
            TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_js_any(result))),
            if_notobject,
            GotoHint::None,
        );
        let heap_object_result = cast!(self, result, JSAny, JSAnyNotSmi);
        let result_map = self.load_map(TNode::from_t_node_js_any_not_smi(heap_object_result));
        self.goto_if_not(
            TNode::from_t_node(self.js_any_is_not_primitive_map(result_map)),
            if_notobject,
            GotoHint::None,
        );
        // iterator_complete
        // 2. Return ToBoolean(? Get(iterResult, "done")).
        self.iterator_complete_code_assembler_label(context, heap_object_result, if_done, fast_iterator_result_map);
        self.goto(return_result);
        self.bind(if_notobject);
        self.call_runtime_with_arg_2::<Object, JSAny>(
            FunctionId::ThrowIteratorResultNotAnObject,
            TNode::from_t_node_context(context),
            result,
        );
        self.unreachable();
        self.bind(return_result);
        cast!(self, heap_object_result, JSAnyNotSmi, JSReceiver)
    }

    /// https://tc39.es/ecma262/#sec-iteratorcomplete
    pub unsafe fn iterator_complete_code_assembler_label(
        &self,
        context: TNode<Context>,
        iterator: TNode<JSAnyNotSmi>,
        if_done: Ptr<CodeAssemblerLabel>,
        fast_iterator_result_map: optional_3<TNode<Map>>,
    ) {
        rt::dcheck!(!if_done.is_null());
        rt::object!(
            return_result =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        let result_map = self.load_map(TNode::from_t_node_js_any_not_smi(iterator));
        if fast_iterator_result_map.to_bool() {
            // Fast iterator result case:
            rt::object!(
                if_generic =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            // 4. Return result.
            self.goto_if_not(
                TNode::from_t_node(self.tagged_equal(
                    TNode::from_t_node_map(result_map),
                    TNode::from_t_node_map(*fast_iterator_result_map.deref_mut_2()),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2002_VALUE.p() }),
                )),
                if_generic,
                GotoHint::None,
            );
            // 2. Return ToBoolean(? Get(iterResult, "done")).
            let done = self
                .load_object_field(TNode::from_t_node_js_any_not_smi(iterator), JSIteratorResult::DONE_OFFSET as i32);
            self.branch_if_to_boolean_is_true(done, if_done, return_result);
            self.bind(if_generic);
        }
        // Generic iterator result case:
        // 2. Return ToBoolean(? Get(iterResult, "done")).
        let done = self.get_property(
            context,
            TNode::from_t_node_js_any_not_smi(iterator),
            Handle_2::from_handle(self.factory().done_string()),
        );
        self.branch_if_to_boolean_is_true(TNode::from_t_node_js_any(done), if_done, return_result);
        self.bind(return_result);
    }

    /// https://tc39.es/ecma262/#sec-iteratorvalue
    /// Return the `value` field from an iterator.
    /// `fast_iterator_result_map` refers to the map for the JSIteratorResult
    /// object, loaded from the native context.
    pub unsafe fn iterator_value(
        &self,
        context: TNode<Context>,
        result: TNode<JSReceiver>,
        fast_iterator_result_map: optional_3<TNode<Map>>,
    ) -> TNode<JSAny> {
        rt::object!(
            exit = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            TypedCodeAssemblerVariable<JSAny>,
            var_value = TypedCodeAssemblerVariable::<JSAny>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_JS_ANY as u8 }>(
                self.base_code_assembler.p()
            )
        );
        if fast_iterator_result_map.to_bool() {
            // Fast iterator result case:
            rt::object!(
                if_generic =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            let map = self.load_map(TNode::from_t_node_js_receiver(result));
            self.goto_if_not(
                TNode::from_t_node(self.tagged_equal(
                    TNode::from_t_node_map(map),
                    TNode::from_t_node_map(*fast_iterator_result_map.deref_mut_2()),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2065_VALUE.p() }),
                )),
                if_generic,
                GotoHint::None,
            );
            var_value.assign(cast!(
                self,
                self.load_object_field(TNode::from_t_node_js_receiver(result), JSIteratorResult::VALUE_OFFSET as i32),
                Object,
                JSAny
            ));
            self.goto(exit);
            self.bind(if_generic);
        }
        // Generic iterator result case:
        var_value.assign(self.get_property(
            context,
            TNode::from_t_node_js_receiver(result),
            Handle_2::from_handle(self.factory().value_string()),
        ));
        self.goto(exit);
        self.bind(exit);
        var_value.value()
    }

    pub unsafe fn iterate(
        &self,
        context: TNode<Context>,
        iterable: TNode<JSAny>,
        func: Ptr<function<*const __policy_storage, *mut TNode<Object>>>,
        merged_variables: initializer_list<Ptr<CodeAssemblerVariable>>,
    ) {
        self.iterate_object(
            context,
            iterable,
            TNode::from_t_node_js_any(self.get_iterator_method(context, iterable)),
            Ptr::to(&mut rt::scoped(function::new_copy(func)).0),
            merged_variables,
        );
    }

    pub unsafe fn iterate_object(
        &self,
        context: TNode<Context>,
        iterable: TNode<JSAny>,
        iterable_fn: TNode<Object>,
        func: Ptr<function<*const __policy_storage, *mut TNode<Object>>>,
        merged_variables: initializer_list<Ptr<CodeAssemblerVariable>>,
    ) {
        self.iterate_object_fn(
            context,
            iterable,
            iterable_fn,
            Ptr::to(&mut rt::scoped::<function_3<TNode<BoolT>>>(rt::function!(move || self.int32_true_constant())).0),
            Ptr::to(&mut rt::scoped(function::new_copy(func)).0),
            merged_variables,
        );
    }

    pub unsafe fn iterate_object_fn(
        &self,
        context: TNode<Context>,
        iterable: TNode<JSAny>,
        iterable_fn: TNode<Object>,
        condition: Ptr<function_3<TNode<BoolT>>>,
        func: Ptr<function<*const __policy_storage, *mut TNode<Object>>>,
        merged_variables: initializer_list<Ptr<CodeAssemblerVariable>>,
    ) {
        rt::object!(
            done = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            early_break =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        let iterator_record = self.get_iterator_with_method(context, iterable, iterable_fn);
        rt::object!(
            if_exception =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_exception = TypedCodeAssemblerVariable::<Object>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            loop_start = CodeAssemblerLabel::construct_with_vars(
                self.base_code_assembler.p(),
                merged_variables,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        self.goto(loop_start);
        self.bind(loop_start);
        self.goto_if_not(TNode::from_t_node(condition.call()), early_break, GotoHint::None);
        let next = self.iterator_step_code_assembler_label(
            context,
            iterator_record.p(),
            done,
            optional_3::from_nullopt_t(NULLOPT),
        );
        let next_value = TNode::<Object>::from_t_node_js_any(self.iterator_value(
            context,
            next,
            optional_3::from_nullopt_t(NULLOPT),
        ));
        {
            rt::object!(
                handler = ScopedExceptionHandler::construct_code_assembler_label(
                    self.base_code_assembler.p(),
                    if_exception,
                    var_exception
                )
            );
            func.call_2(next_value);
        }
        self.goto(loop_start);
        if early_break.is_used() {
            self.bind(early_break);
            self.base_torque_generated_exported_macros_assembler.IteratorClose(context, iterator_record);
            self.goto(done);
        }
        if if_exception.is_used() {
            self.bind(if_exception);
            let message = TNode::<HeapObject>::from_t_node_the_hole_union(self.get_pending_message());
            self.set_pending_message(TNode::from_t_node_the_hole_read_only(self.the_hole_constant()));
            self.base_torque_generated_exported_macros_assembler
                .IteratorCloseOnException(context, iterator_record.object);
            self.call_runtime_t_node_object::<HeapObject>(
                FunctionId::ReThrowWithMessage,
                TNode::from_t_node_context(context),
                var_exception.value(),
                message,
            );
            self.unreachable();
        }
        self.bind(done);
    }

    /// https://tc39.es/ecma262/#sec-iterabletolist
    /// Build a JSArray by iterating over {iterable} using {iterator_fn},
    /// following the ECMAscript operation with the same name.
    pub unsafe fn iterable_to_list(
        &self,
        context: TNode<Context>,
        iterable: TNode<JSAny>,
        iterator_fn: TNode<Object>,
    ) -> TNode<JSArray> {
        rt::object!(values = GrowableFixedArray::construct(self.state()));
        self.fill_fixed_array_from_iterable(context, iterable, iterator_fn, values);
        values.to_js_array(context)
    }

    pub unsafe fn iterable_to_fixed_array(
        &self,
        context: TNode<Context>,
        iterable: TNode<JSAny>,
        iterator_fn: TNode<Object>,
    ) -> TNode<FixedArray> {
        rt::object!(values = GrowableFixedArray::construct(self.state()));
        self.fill_fixed_array_from_iterable(context, iterable, iterator_fn, values);
        let new_array = values.to_fixed_array();
        new_array
    }

    pub unsafe fn fill_fixed_array_from_iterable(
        &self,
        context: TNode<Context>,
        iterable: TNode<JSAny>,
        iterator_fn: TNode<Object>,
        values: Ptr<GrowableFixedArray>,
    ) {
        // 1. Let iteratorRecord be ? GetIterator(items, method) (handled by Iterate).

        // 2. Let values be a new empty List.

        // The GrowableFixedArray has already been created. It's ok if we do this step
        // out of order, since creating an empty List is not observable.

        // 3. Let next be true. (handled by Iterate)
        // 4. Repeat, while next is not false (handled by Iterate)
        self.iterate_object(
            context,
            iterable,
            iterator_fn,
            Ptr::to(
                &mut rt::scoped::<function<*const __policy_storage, *mut TNode<Object>>>(rt::function!(
                    move |value: *mut TNode<Object>| {
                        let value = *value;
                        // Handled by Iterate:
                        //  a. Set next to ? IteratorStep(iteratorRecord).
                        //  b. If next is not false, then
                        //   i. Let nextValue be ? IteratorValue(next).

                        //   ii. Append nextValue to the end of the List values.
                        values.push(value);
                    }
                ))
                .0,
            ),
            initializer_list::of(&[
                values.var_array().cast(),
                values.var_capacity().cast(),
                values.var_length().cast(),
            ]),
        );
    }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-iterabletolist
    pub unsafe fn IterableToList(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // https://tc39.es/ecma262/#sec-iterabletolist
        rt::object!(assembler = IterableToListAssembler::construct(state));
        state.set_initial_debug_information(
            c"IterableToList".p(),
            c"../../src/builtins/builtins-iterator-gen.cc".p(),
            265,
        );
        assembler.emit_builtin_prolog(builtin::IterableToList);
        assembler.generate_iterable_to_list_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IterableToListAssembler {
    pub base: IteratorBuiltinsAssembler,
}

rt::derives!(IterableToListAssembler, base: IteratorBuiltinsAssembler);

impl IterableToListAssembler {
    pub unsafe fn generate_iterable_to_list_impl(&self) {
        let context = self.parameter::<Context>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_46::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1881_VALUE.p() }),
        );
        let iterable = self.parameter::<JSAny>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_46::Iterable,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_885_VALUE.p() }),
        );
        let iterator_fn = self.parameter::<Object>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_46::IteratorFn,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1204_VALUE.p() }),
        );
        self.return_(TNode::from_t_node_js_array(self.iterable_to_list(context, iterable, iterator_fn)));
    }

    #[inline]
    pub unsafe fn destroy(&self) { IteratorBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        IteratorBuiltinsAssembler::construct(self, state);
        // https://tc39.es/ecma262/#sec-iterabletolist
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_46,
        loc: SourceLocation,
    ) -> TNode<T> {
        // https://tc39.es/ecma262/#sec-iterabletolist
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

impl rt::Destroy for IterableToListAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut IterableToListAssembler) { IterableToListAssembler::destroy(&*this) }
}

impl Generate {
    pub unsafe fn IterableToFixedArray(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = IterableToFixedArrayAssembler::construct(state));
        state.set_initial_debug_information(
            c"IterableToFixedArray".p(),
            c"../../src/builtins/builtins-iterator-gen.cc".p(),
            273,
        );
        assembler.emit_builtin_prolog(builtin::IterableToFixedArray);
        assembler.generate_iterable_to_fixed_array_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IterableToFixedArrayAssembler {
    pub base: IteratorBuiltinsAssembler,
}

rt::derives!(IterableToFixedArrayAssembler, base: IteratorBuiltinsAssembler);

impl IterableToFixedArrayAssembler {
    pub unsafe fn generate_iterable_to_fixed_array_impl(&self) {
        let context = self.parameter::<Context>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_43::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_9_VALUE.p() }),
        );
        let iterable = self.parameter::<JSAny>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_43::Iterable,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1166_VALUE.p() }),
        );
        let iterator_fn = self.parameter::<Object>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_43::IteratorFn,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1982_VALUE.p() }),
        );
        self.return_(TNode::from_t_node_fixed_array(self.iterable_to_fixed_array(context, iterable, iterator_fn)));
    }

    #[inline]
    pub unsafe fn destroy(&self) { IteratorBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        IteratorBuiltinsAssembler::construct(self, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_43,
        loc: SourceLocation,
    ) -> TNode<T> {
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

impl rt::Destroy for IterableToFixedArrayAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut IterableToFixedArrayAssembler) { IterableToFixedArrayAssembler::destroy(&*this) }
}

impl Generate {
    pub unsafe fn IterableToFixedArrayForWasm(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = IterableToFixedArrayForWasmAssembler::construct(state));
        state.set_initial_debug_information(
            c"IterableToFixedArrayForWasm".p(),
            c"../../src/builtins/builtins-iterator-gen.cc".p(),
            282,
        );
        assembler.emit_builtin_prolog(builtin::IterableToFixedArrayForWasm);
        assembler.generate_iterable_to_fixed_array_for_wasm_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IterableToFixedArrayForWasmAssembler {
    pub base: IteratorBuiltinsAssembler,
}

rt::derives!(IterableToFixedArrayForWasmAssembler, base: IteratorBuiltinsAssembler);

impl IterableToFixedArrayForWasmAssembler {
    pub unsafe fn generate_iterable_to_fixed_array_for_wasm_impl(&self) {
        let context = self.parameter::<Context>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_44::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1158_VALUE.p() }),
        );
        let iterable = self.parameter::<JSAny>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_44::Iterable,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_469_VALUE.p() }),
        );
        let expected_length = self.parameter::<Smi>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_44::ExpectedLength,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1279_VALUE.p() }),
        );
        let iterator_fn = TNode::<Object>::from_t_node_js_any(self.get_iterator_method(context, iterable));
        rt::object!(values = GrowableFixedArray::construct(self.state()));
        rt::object!(
            done = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.fill_fixed_array_from_iterable(context, iterable, iterator_fn, values);
        self.goto_if(
            TNode::from_t_node(self.word_equal(
                TNode::from_t_node_int_ptr_t(self.positive_smi_untag(expected_length)),
                TNode::from_t_node_int_ptr_t(values.var_length().value()),
            )),
            done,
            GotoHint::None,
        );
        self.return_(self.call_runtime_with_arg_2::<Object, Smi>(
            FunctionId::ThrowTypeError,
            TNode::from_t_node_context(context),
            self.smi_constant_message_template(MessageTemplate::WasmTrapMultiReturnLengthMismatch),
        ));
        self.bind(done);
        self.return_(TNode::from_t_node_fixed_array(values.var_array().value()));
    }

    #[inline]
    pub unsafe fn destroy(&self) { IteratorBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        IteratorBuiltinsAssembler::construct(self, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_44,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(self, index as i32, loc)
    }
}

impl rt::Destroy for IterableToFixedArrayForWasmAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut IterableToFixedArrayForWasmAssembler) {
        IterableToFixedArrayForWasmAssembler::destroy(&*this)
    }
}

impl IteratorBuiltinsAssembler {
    /// Currently at https://tc39.es/proposal-intl-list-format/
    /// https://tc39.es/ecma262/#sec-createstringlistfromiterable
    pub unsafe fn string_list_from_iterable(
        &self,
        mut context: TNode<Context>,
        iterable: TNode<JSAny>,
    ) -> TNode<FixedArray> {
        rt::object!(
            done = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(list = GrowableFixedArray::construct(self.state()));
        // 1. If iterable is undefined, then
        //   a. Return a new empty List.
        self.goto_if(
            TNode::from_t_node(self.is_undefined(
                TNode::from_t_node_js_any(iterable),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_499_VALUE.p() }),
            )),
            done,
            GotoHint::None,
        );
        // 2. Let iteratorRecord be ? GetIterator(items) (handled by Iterate).

        // 3. Let list be a new empty List.

        // 4. Let next be true (handled by Iterate).
        // 5. Repeat, while next is not false (handled by Iterate).
        self.iterate(
            context,
            iterable,
            Ptr::to(
                &mut rt::scoped::<function<*const __policy_storage, *mut TNode<Object>>>(rt::function!({
                    let context = context.p();
                    move |next_value: *mut TNode<Object>| {
                        let next_value = *next_value;
                        // Handled by Iterate:
                        //  a. Set next to ? IteratorStep(iteratorRecord).
                        //  b. If next is not false, then
                        //   i. Let nextValue be ? IteratorValue(next).

                        //   ii. If Type(nextValue) is not String, then
                        rt::object!(
                            if_isnotstringtype = CodeAssemblerLabel::construct(
                                self.base_code_assembler.p(),
                                CodeAssemblerLabelType::Deferred
                            )
                        );
                        rt::object!(
                            loop_body_end = CodeAssemblerLabel::construct(
                                self.base_code_assembler.p(),
                                CodeAssemblerLabelType::NonDeferred
                            )
                        );
                        self.goto_if(
                            TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(next_value))),
                            if_isnotstringtype,
                            GotoHint::None,
                        );
                        let next_value_type = self.load_instance_type(cast!(self, next_value, Object, HeapObject));
                        self.goto_if_not(
                            TNode::from_t_node(
                                self.is_string_instance_type(TNode::from_t_node_uint16_t(next_value_type)),
                            ),
                            if_isnotstringtype,
                            GotoHint::None,
                        );
                        //   iii. Append nextValue to the end of the List list.
                        list.push(next_value);
                        self.goto(loop_body_end);
                        // 5.b.ii
                        self.bind(if_isnotstringtype);
                        // 1. Let error be ThrowCompletion(a newly created TypeError object).

                        self.call_runtime_object_t_node::<Object, Smi>(
                            FunctionId::ThrowTypeError,
                            TNode::from_t_node_context(*context),
                            self.smi_constant_message_template(MessageTemplate::IterableYieldedNonString),
                            next_value,
                        );
                        // 2. Return ? IteratorClose(iteratorRecord, error). (handled by
                        // Iterate).
                        self.unreachable();
                        self.bind(loop_body_end);
                    }
                }))
                .0,
            ),
            initializer_list::of(&[list.var_array().cast(), list.var_length().cast(), list.var_capacity().cast()]),
        );
        self.goto(done);
        self.bind(done);
        // 6. Return list.
        list.to_fixed_array()
    }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-createstringlistfromiterable
    pub unsafe fn StringListFromIterable(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // https://tc39.es/ecma262/#sec-createstringlistfromiterable
        rt::object!(assembler = StringListFromIterableAssembler::construct(state));
        state.set_initial_debug_information(
            c"StringListFromIterable".p(),
            c"../../src/builtins/builtins-iterator-gen.cc".p(),
            363,
        );
        assembler.emit_builtin_prolog(builtin::StringListFromIterable);
        assembler.generate_string_list_from_iterable_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringListFromIterableAssembler {
    pub base: IteratorBuiltinsAssembler,
}

rt::derives!(StringListFromIterableAssembler, base: IteratorBuiltinsAssembler);

impl StringListFromIterableAssembler {
    pub unsafe fn generate_string_list_from_iterable_impl(&self) {
        let context = self.parameter::<Context>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_66::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_86_VALUE.p() }),
        );
        let iterable = self.parameter::<JSAny>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_66::Iterable,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1144_VALUE.p() }),
        );
        self.return_(TNode::from_t_node_fixed_array(self.string_list_from_iterable(context, iterable)));
    }

    #[inline]
    pub unsafe fn destroy(&self) { IteratorBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_66,
        loc: SourceLocation,
    ) -> TNode<T> {
        // https://tc39.es/ecma262/#sec-createstringlistfromiterable
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        IteratorBuiltinsAssembler::construct(self, state);
        // https://tc39.es/ecma262/#sec-createstringlistfromiterable
    }
}

impl rt::Destroy for StringListFromIterableAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StringListFromIterableAssembler) { StringListFromIterableAssembler::destroy(&*this) }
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
        let state = Ptr::new(state);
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
        rt::object!(assembler = IterableToListMayPreserveHolesAssembler::construct(state));
        state.set_initial_debug_information(
            c"IterableToListMayPreserveHoles".p(),
            c"../../src/builtins/builtins-iterator-gen.cc".p(),
            380,
        );
        assembler.emit_builtin_prolog(builtin::IterableToListMayPreserveHoles);
        assembler.generate_iterable_to_list_may_preserve_holes_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IterableToListMayPreserveHolesAssembler {
    pub base: IteratorBuiltinsAssembler,
}

rt::derives!(IterableToListMayPreserveHolesAssembler, base: IteratorBuiltinsAssembler);

impl IterableToListMayPreserveHolesAssembler {
    pub unsafe fn generate_iterable_to_list_may_preserve_holes_impl(&self) {
        let context = self.parameter::<Context>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_47::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_572_VALUE.p() }),
        );
        let iterable = self.parameter::<Object>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_47::Iterable,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_691_VALUE.p() }),
        );
        let iterator_fn = self.parameter::<Object>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_47::IteratorFn,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1271_VALUE.p() }),
        );
        rt::object!(
            slow_path =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.goto_if_not(
            TNode::from_t_node(
                self.base_torque_generated_exported_macros_assembler
                    .IsFastJSArrayWithNoCustomIteration(context, iterable),
            ),
            slow_path,
            GotoHint::None,
        );
        // The fast path will copy holes to the new array.
        self.tail_call_builtin_with_arg::<Object>(
            builtin::CloneFastJSArray,
            TNode::from_t_node_context(context),
            iterable,
        );
        self.bind(slow_path);
        self.tail_call_builtin_with_2_args::<Object, Object>(
            builtin::IterableToList,
            TNode::from_t_node_context(context),
            iterable,
            iterator_fn,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { IteratorBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        IteratorBuiltinsAssembler::construct(self, state);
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
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_47,
        loc: SourceLocation,
    ) -> TNode<T> {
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
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

impl rt::Destroy for IterableToListMayPreserveHolesAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut IterableToListMayPreserveHolesAssembler) {
        IterableToListMayPreserveHolesAssembler::destroy(&*this)
    }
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
        let state = Ptr::new(state);
        // This builtin always returns a new JSArray and is thus safe to use even in the
        // presence of code that may call back into user-JS. This builtin will take the
        // fast path if the iterable is a fast array and the Array prototype and the
        // Symbol.iterator is untouched. The fast path skips the iterator and copies the
        // backing store to the new array. Note that if the array has holes, the holes
        // will be converted to undefined values in the new array (unlike
        // IterableToListMayPreserveHoles builtin).
        rt::object!(assembler = IterableToListConvertHolesAssembler::construct(state));
        state.set_initial_debug_information(
            c"IterableToListConvertHoles".p(),
            c"../../src/builtins/builtins-iterator-gen.cc".p(),
            403,
        );
        assembler.emit_builtin_prolog(builtin::IterableToListConvertHoles);
        assembler.generate_iterable_to_list_convert_holes_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IterableToListConvertHolesAssembler {
    pub base: IteratorBuiltinsAssembler,
}

rt::derives!(IterableToListConvertHolesAssembler, base: IteratorBuiltinsAssembler);

impl IterableToListConvertHolesAssembler {
    pub unsafe fn generate_iterable_to_list_convert_holes_impl(&self) {
        let context = self.parameter::<Context>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_45::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_300_VALUE.p() }),
        );
        let iterable = self.parameter::<Object>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_45::Iterable,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1930_VALUE.p() }),
        );
        let iterator_fn = self.parameter::<Object>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_45::IteratorFn,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_104_VALUE.p() }),
        );
        rt::object!(
            slow_path =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.goto_if_not(
            TNode::from_t_node(
                self.base_torque_generated_exported_macros_assembler
                    .IsFastJSArrayWithNoCustomIteration(context, iterable),
            ),
            slow_path,
            GotoHint::None,
        );
        // The fast path will convert holes to undefined values in the new array.
        self.tail_call_builtin_with_arg::<Object>(
            builtin::CloneFastJSArrayFillingHoles,
            TNode::from_t_node_context(context),
            iterable,
        );
        self.bind(slow_path);
        self.tail_call_builtin_with_2_args::<Object, Object>(
            builtin::IterableToList,
            TNode::from_t_node_context(context),
            iterable,
            iterator_fn,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { IteratorBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        IteratorBuiltinsAssembler::construct(self, state);
        // This builtin always returns a new JSArray and is thus safe to use even in the
        // presence of code that may call back into user-JS. This builtin will take the
        // fast path if the iterable is a fast array and the Array prototype and the
        // Symbol.iterator is untouched. The fast path skips the iterator and copies the
        // backing store to the new array. Note that if the array has holes, the holes
        // will be converted to undefined values in the new array (unlike
        // IterableToListMayPreserveHoles builtin).
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_45,
        loc: SourceLocation,
    ) -> TNode<T> {
        // This builtin always returns a new JSArray and is thus safe to use even in the
        // presence of code that may call back into user-JS. This builtin will take the
        // fast path if the iterable is a fast array and the Array prototype and the
        // Symbol.iterator is untouched. The fast path skips the iterator and copies the
        // backing store to the new array. Note that if the array has holes, the holes
        // will be converted to undefined values in the new array (unlike
        // IterableToListMayPreserveHoles builtin).
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

impl rt::Destroy for IterableToListConvertHolesAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut IterableToListConvertHolesAssembler) {
        IterableToListConvertHolesAssembler::destroy(&*this)
    }
}

impl IteratorBuiltinsAssembler {
    pub unsafe fn fast_iterable_to_list_js_array(
        &self,
        context: TNode<Context>,
        maybe_iterable: TNode<JSAny>,
        var_result: Ptr<TypedCodeAssemblerVariable<JSArray>>,
        slow: Ptr<CodeAssemblerLabel>,
    ) {
        rt::object!(
            done = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.goto_if_force_slow_path(slow);
        // Always call the `next()` builtins when the debugger is
        // active, to ensure we capture side-effects correctly.
        self.goto_if(TNode::from_t_node(self.is_debug_active()), slow, GotoHint::None);
        self.goto_if(
            TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_js_any(maybe_iterable))),
            slow,
            GotoHint::None,
        );
        let iterable = cast!(self, maybe_iterable, JSAny, JSAnyNotSmi);
        // Check FastJSArrayForReadWithNoCustomIteration case.
        {
            rt::object!(
                check_next =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            self.goto_if_not(
                TNode::from_t_node(
                    self.base_torque_generated_exported_macros_assembler.IsFastJSArrayForReadWithNoCustomIteration(
                        context,
                        TNode::from_t_node_js_any_not_smi(iterable),
                    ),
                ),
                check_next,
                GotoHint::None,
            );
            // Fast path for fast JSArray.
            var_result.assign(cast!(
                self,
                self.call_builtin_with_arg::<Object, JSAnyNotSmi>(
                    builtin::CloneFastJSArrayFillingHoles,
                    TNode::from_t_node_context(context),
                    iterable
                ),
                Object,
                JSArray
            ));
            self.goto(done);
            self.bind(check_next);
        }
        // Check StringPrimitiveWithNoCustomIteration case.
        {
            rt::object!(
                if_fast =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                check_next =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(string_assembler = StringBuiltinsAssembler::construct(self.state()));
            string_assembler.branch_if_string_primitive_with_no_custom_iteration(iterable, if_fast, check_next);
            self.bind(if_fast);
            let length = self.load_string_length_as_word32(cast!(self, iterable, JSAnyNotSmi, String));
            // Use string length as conservative approximation of number of
            // codepoints.
            self.goto_if(
                TNode::from_t_node(self.uint32_greater_than(
                    TNode::from_t_node_uint32_t(length),
                    TNode::from_t_node_uint32_t(self.uint32_constant(JSArray::MAX_FAST_ARRAY_LENGTH)),
                )),
                slow,
                GotoHint::None,
            );
            var_result.assign(cast!(
                self,
                self.call_builtin_with_arg::<Object, JSAnyNotSmi>(
                    builtin::StringToList,
                    TNode::from_t_node_context(context),
                    iterable
                ),
                Object,
                JSArray
            ));
            self.goto(done);
            self.bind(check_next);
        }
        // Check FastIterableToListInterceptor case.
        {
            rt::object!(
                if_fast =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                check_next =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            self.branch_if_fast_iterable_to_list_interceptor(iterable, if_fast, check_next);
            self.bind(if_fast);
            let result = self.call_runtime_with_arg_2::<Object, JSAnyNotSmi>(
                FunctionId::IterableToListWithInterceptor,
                TNode::from_t_node_context(context),
                iterable,
            );
            var_result.assign(cast!(self, result, Object, JSArray));
            self.goto(done);
            self.bind(check_next);
        }
        // Check IterableWithOriginalKeyOrValueMapIterator case.
        {
            rt::object!(
                if_fast =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                check_next =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            branch_if_iterable_with_original_key_or_value_map_iterator(
                self.state(),
                TNode::from_t_node_js_any_not_smi(iterable),
                context,
                if_fast,
                check_next,
            );
            self.bind(if_fast);
            var_result.assign(cast!(
                self,
                self.call_builtin_with_arg::<Object, JSAnyNotSmi>(
                    builtin::MapIteratorToList,
                    TNode::from_t_node_context(context),
                    iterable
                ),
                Object,
                JSArray
            ));
            self.goto(done);
            self.bind(check_next);
        }
        // Check IterableWithOriginalValueSetIterator case.
        {
            rt::object!(
                if_fast =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                check_next =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            branch_if_iterable_with_original_value_set_iterator(
                self.state(),
                TNode::from_t_node_js_any_not_smi(iterable),
                context,
                if_fast,
                check_next,
            );
            self.bind(if_fast);
            var_result.assign(cast!(
                self,
                self.call_builtin_with_arg::<Object, JSAnyNotSmi>(
                    builtin::SetOrSetIteratorToList,
                    TNode::from_t_node_context(context),
                    iterable
                ),
                Object,
                JSArray
            ));
            self.goto(done);
            self.bind(check_next);
        }
        self.goto(slow);
        self.bind(done);
    }

    pub unsafe fn fast_iterable_to_list(
        &self,
        context: TNode<Context>,
        iterable: TNode<JSAny>,
        slow: Ptr<CodeAssemblerLabel>,
    ) -> TNode<JSArray> {
        rt::object!(
            TypedCodeAssemblerVariable<JSArray>,
            var_fast_result = TypedCodeAssemblerVariable::<JSArray>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_JS_ARRAY as u8 },
            >(self.base_code_assembler.p())
        );
        self.fast_iterable_to_list_js_array(context, iterable, var_fast_result, slow);
        var_fast_result.value()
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
        let state = Ptr::new(state);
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
        rt::object!(assembler = IterableToListWithSymbolLookupAssembler::construct(state));
        state.set_initial_debug_information(
            c"IterableToListWithSymbolLookup".p(),
            c"../../src/builtins/builtins-iterator-gen.cc".p(),
            536,
        );
        assembler.emit_builtin_prolog(builtin::IterableToListWithSymbolLookup);
        assembler.generate_iterable_to_list_with_symbol_lookup_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IterableToListWithSymbolLookupAssembler {
    pub base: IteratorBuiltinsAssembler,
}

rt::derives!(IterableToListWithSymbolLookupAssembler, base: IteratorBuiltinsAssembler);

impl IterableToListWithSymbolLookupAssembler {
    pub unsafe fn generate_iterable_to_list_with_symbol_lookup_impl(&self) {
        let context = self.parameter::<Context>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_62::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1901_VALUE.p() }),
        );
        let iterable = self.parameter::<JSAny>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_62::Iterable,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_610_VALUE.p() }),
        );
        rt::object!(
            slow_path =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.goto_if_force_slow_path(slow_path);
        rt::object!(
            TypedCodeAssemblerVariable<JSArray>,
            var_result = TypedCodeAssemblerVariable::<JSArray>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_JS_ARRAY as u8 },
            >(self.base_code_assembler.p())
        );
        self.fast_iterable_to_list_js_array(context, iterable, var_result, slow_path);
        self.return_(TNode::from_t_node_js_array(var_result.value()));
        self.bind(slow_path);
        let iterator_fn = TNode::<Object>::from_t_node_js_any(self.get_iterator_method(context, iterable));
        self.tail_call_builtin_with_2_args::<JSAny, Object>(
            builtin::IterableToList,
            TNode::from_t_node_context(context),
            iterable,
            iterator_fn,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { IteratorBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        IteratorBuiltinsAssembler::construct(self, state);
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
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_62,
        loc: SourceLocation,
    ) -> TNode<T> {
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
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

impl rt::Destroy for IterableToListWithSymbolLookupAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut IterableToListWithSymbolLookupAssembler) {
        IterableToListWithSymbolLookupAssembler::destroy(&*this)
    }
}

impl Generate {
    pub unsafe fn GetIteratorWithFeedbackLazyDeoptContinuation(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = GetIteratorWithFeedbackLazyDeoptContinuationAssembler::construct(state));
        state.set_initial_debug_information(
            c"GetIteratorWithFeedbackLazyDeoptContinuation".p(),
            c"../../src/builtins/builtins-iterator-gen.cc".p(),
            556,
        );
        assembler.emit_builtin_prolog(builtin::GetIteratorWithFeedbackLazyDeoptContinuation);
        assembler.generate_get_iterator_with_feedback_lazy_deopt_continuation_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetIteratorWithFeedbackLazyDeoptContinuationAssembler {
    pub base: IteratorBuiltinsAssembler,
}

rt::derives!(GetIteratorWithFeedbackLazyDeoptContinuationAssembler, base: IteratorBuiltinsAssembler);

impl GetIteratorWithFeedbackLazyDeoptContinuationAssembler {
    pub unsafe fn generate_get_iterator_with_feedback_lazy_deopt_continuation_impl(&self) {
        let context = self.parameter::<Context>(
            GetIteratorStackParameterDescriptorParameterIndices::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1030_VALUE.p() }),
        );
        let receiver = self.parameter::<Object>(
            GetIteratorStackParameterDescriptorParameterIndices::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1878_VALUE.p() }),
        );
        // TODO(v8:10047): Use TaggedIndex here once TurboFan supports it.
        let call_slot_smi = self.parameter::<Smi>(
            GetIteratorStackParameterDescriptorParameterIndices::CallSlot,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_247_VALUE.p() }),
        );
        let feedback = self.parameter::<FeedbackVector>(
            GetIteratorStackParameterDescriptorParameterIndices::Feedback,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1825_VALUE.p() }),
        );
        let iterator_method = self.parameter::<Object>(
            GetIteratorStackParameterDescriptorParameterIndices::Result,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2089_VALUE.p() }),
        );
        // Note, that the builtin also expects the call_slot as a Smi.
        let result = self.call_builtin_with_4_args::<Object, Object, Object, Smi, FeedbackVector>(
            builtin::CallIteratorWithFeedback,
            TNode::from_t_node_context(context),
            receiver,
            iterator_method,
            call_slot_smi,
            feedback,
        );
        self.return_(result);
    }

    #[inline]
    pub unsafe fn destroy(&self) { IteratorBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        IteratorBuiltinsAssembler::construct(self, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: GetIteratorStackParameterDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(self, index as i32, loc)
    }
}

impl rt::Destroy for GetIteratorWithFeedbackLazyDeoptContinuationAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut GetIteratorWithFeedbackLazyDeoptContinuationAssembler) {
        GetIteratorWithFeedbackLazyDeoptContinuationAssembler::destroy(&*this)
    }
}

impl Generate {
    pub unsafe fn CallIteratorWithFeedbackLazyDeoptContinuation(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = CallIteratorWithFeedbackLazyDeoptContinuationAssembler::construct(state));
        state.set_initial_debug_information(
            c"CallIteratorWithFeedbackLazyDeoptContinuation".p(),
            c"../../src/builtins/builtins-iterator-gen.cc".p(),
            572,
        );
        assembler.emit_builtin_prolog(builtin::CallIteratorWithFeedbackLazyDeoptContinuation);
        assembler.generate_call_iterator_with_feedback_lazy_deopt_continuation_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallIteratorWithFeedbackLazyDeoptContinuationAssembler {
    pub base: IteratorBuiltinsAssembler,
}

rt::derives!(CallIteratorWithFeedbackLazyDeoptContinuationAssembler, base: IteratorBuiltinsAssembler);

impl CallIteratorWithFeedbackLazyDeoptContinuationAssembler {
    pub unsafe fn generate_call_iterator_with_feedback_lazy_deopt_continuation_impl(&self) {
        let context = self.parameter::<Context>(
            SingleParameterOnStackDescriptorParameterIndices::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_256_VALUE.p() }),
        );
        let iterator = self.parameter::<Object>(
            SingleParameterOnStackDescriptorParameterIndices::Argument,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_717_VALUE.p() }),
        );
        self.throw_if_not_js_receiver(
            context,
            iterator,
            MessageTemplate::SymbolIteratorInvalid,
            Ptr::new(rt::EMPTY.as_ptr()),
        );
        self.return_(iterator);
    }

    #[inline]
    pub unsafe fn destroy(&self) { IteratorBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        IteratorBuiltinsAssembler::construct(self, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: SingleParameterOnStackDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T> {
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

impl rt::Destroy for CallIteratorWithFeedbackLazyDeoptContinuationAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallIteratorWithFeedbackLazyDeoptContinuationAssembler) {
        CallIteratorWithFeedbackLazyDeoptContinuationAssembler::destroy(&*this)
    }
}

impl Generate {
    pub unsafe fn ForOfNextResultDeoptContinuation(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = ForOfNextResultDeoptContinuationAssembler::construct(state));
        state.set_initial_debug_information(
            c"ForOfNextResultDeoptContinuation".p(),
            c"../../src/builtins/builtins-iterator-gen.cc".p(),
            581,
        );
        assembler.emit_builtin_prolog(builtin::ForOfNextResultDeoptContinuation);
        assembler.generate_for_of_next_result_deopt_continuation_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForOfNextResultDeoptContinuationAssembler {
    pub base: IteratorBuiltinsAssembler,
}

rt::derives!(ForOfNextResultDeoptContinuationAssembler, base: IteratorBuiltinsAssembler);

impl ForOfNextResultDeoptContinuationAssembler {
    pub unsafe fn generate_for_of_next_result_deopt_continuation_impl(&self) {
        let context = self.parameter::<Context>(
            ForOfNextResultDeoptContinuationDescriptorParameterIndices::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2024_VALUE.p() }),
        );
        let result_object = self.parameter::<Object>(
            ForOfNextResultDeoptContinuationDescriptorParameterIndices::ResultObject,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1645_VALUE.p() }),
        );
        rt::object!(
            is_jsreceiver =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_notjsreceiver =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        self.branch_if_js_receiver(result_object, is_jsreceiver, if_notjsreceiver);
        self.bind(is_jsreceiver);
        let var_done = TNode::<Object>::from_t_node_js_any(self.get_property(
            context,
            cast!(self, result_object, Object, JSAny),
            Handle_2::from_handle(self.factory().done_string()),
        ));
        rt::object!(
            if_done = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_not_done =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.branch_if_to_boolean_is_true(var_done, if_done, if_not_done);
        self.bind(if_done);
        self.return_(TNode::from_t_node_the_hole_read_only(self.the_hole_constant()));
        self.bind(if_not_done);
        let value = TNode::<Object>::from_t_node_js_any(self.get_property(
            context,
            cast!(self, result_object, Object, JSAny),
            Handle_2::from_handle(self.factory().value_string()),
        ));
        self.return_(value);
        self.bind(if_notjsreceiver);
        self.call_runtime_with_arg::<Object>(
            FunctionId::ThrowIteratorResultNotAnObject,
            TNode::from_t_node_context(context),
            result_object,
        );
        self.unreachable();
    }

    #[inline]
    pub unsafe fn destroy(&self) { IteratorBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        IteratorBuiltinsAssembler::construct(self, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: ForOfNextResultDeoptContinuationDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T> {
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

impl rt::Destroy for ForOfNextResultDeoptContinuationAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ForOfNextResultDeoptContinuationAssembler) {
        ForOfNextResultDeoptContinuationAssembler::destroy(&*this)
    }
}

impl Generate {
    pub unsafe fn ForOfNextLoadDoneLazyDeoptContinuation(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = ForOfNextLoadDoneLazyDeoptContinuationAssembler::construct(state));
        state.set_initial_debug_information(
            c"ForOfNextLoadDoneLazyDeoptContinuation".p(),
            c"../../src/builtins/builtins-iterator-gen.cc".p(),
            612,
        );
        assembler.emit_builtin_prolog(builtin::ForOfNextLoadDoneLazyDeoptContinuation);
        assembler.generate_for_of_next_load_done_lazy_deopt_continuation_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForOfNextLoadDoneLazyDeoptContinuationAssembler {
    pub base: IteratorBuiltinsAssembler,
}

rt::derives!(ForOfNextLoadDoneLazyDeoptContinuationAssembler, base: IteratorBuiltinsAssembler);

impl ForOfNextLoadDoneLazyDeoptContinuationAssembler {
    pub unsafe fn generate_for_of_next_load_done_lazy_deopt_continuation_impl(&self) {
        let context = self.parameter::<Context>(
            ForOfNextLoadDoneLazyDeoptContinuationDescriptorParameterIndices::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_842_VALUE.p() }),
        );
        let result_object = self.parameter::<Object>(
            ForOfNextLoadDoneLazyDeoptContinuationDescriptorParameterIndices::ResultObject,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2007_VALUE.p() }),
        );
        let done = self.parameter::<Object>(
            ForOfNextLoadDoneLazyDeoptContinuationDescriptorParameterIndices::Done,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_167_VALUE.p() }),
        );
        rt::object!(
            if_done = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_not_done =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.branch_if_to_boolean_is_true(done, if_done, if_not_done);
        self.bind(if_done);
        self.return_(TNode::from_t_node_the_hole_read_only(self.the_hole_constant()));
        self.bind(if_not_done);
        let value = TNode::<Object>::from_t_node_js_any(self.get_property(
            context,
            cast!(self, result_object, Object, JSAny),
            Handle_2::from_handle(self.factory().value_string()),
        ));
        self.return_(value);
    }

    #[inline]
    pub unsafe fn destroy(&self) { IteratorBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        IteratorBuiltinsAssembler::construct(self, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: ForOfNextLoadDoneLazyDeoptContinuationDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T> {
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

impl rt::Destroy for ForOfNextLoadDoneLazyDeoptContinuationAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ForOfNextLoadDoneLazyDeoptContinuationAssembler) {
        ForOfNextLoadDoneLazyDeoptContinuationAssembler::destroy(&*this)
    }
}

impl Generate {
    pub unsafe fn ForOfNextLoadValueEagerDeoptContinuation(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = ForOfNextLoadValueEagerDeoptContinuationAssembler::construct(state));
        state.set_initial_debug_information(
            c"ForOfNextLoadValueEagerDeoptContinuation".p(),
            c"../../src/builtins/builtins-iterator-gen.cc".p(),
            634,
        );
        assembler.emit_builtin_prolog(builtin::ForOfNextLoadValueEagerDeoptContinuation);
        assembler.generate_for_of_next_load_value_eager_deopt_continuation_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForOfNextLoadValueEagerDeoptContinuationAssembler {
    pub base: IteratorBuiltinsAssembler,
}

rt::derives!(ForOfNextLoadValueEagerDeoptContinuationAssembler, base: IteratorBuiltinsAssembler);

impl ForOfNextLoadValueEagerDeoptContinuationAssembler {
    pub unsafe fn generate_for_of_next_load_value_eager_deopt_continuation_impl(&self) {
        let context = self.parameter::<Context>(
            ForOfNextLoadValueEagerDeoptContinuationDescriptorParameterIndices::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1709_VALUE.p() }),
        );
        let result_object = self.parameter::<Object>(
            ForOfNextLoadValueEagerDeoptContinuationDescriptorParameterIndices::ResultObject,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1088_VALUE.p() }),
        );
        let value = TNode::<Object>::from_t_node_js_any(self.get_property(
            context,
            cast!(self, result_object, Object, JSAny),
            Handle_2::from_handle(self.factory().value_string()),
        ));
        self.return_(value);
    }

    #[inline]
    pub unsafe fn destroy(&self) { IteratorBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        IteratorBuiltinsAssembler::construct(self, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: ForOfNextLoadValueEagerDeoptContinuationDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T> {
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

impl rt::Destroy for ForOfNextLoadValueEagerDeoptContinuationAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ForOfNextLoadValueEagerDeoptContinuationAssembler) {
        ForOfNextLoadValueEagerDeoptContinuationAssembler::destroy(&*this)
    }
}

impl Generate {
    pub unsafe fn ForOfNextLoadValueLazyDeoptContinuation(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = ForOfNextLoadValueLazyDeoptContinuationAssembler::construct(state));
        state.set_initial_debug_information(
            c"ForOfNextLoadValueLazyDeoptContinuation".p(),
            c"../../src/builtins/builtins-iterator-gen.cc".p(),
            644,
        );
        assembler.emit_builtin_prolog(builtin::ForOfNextLoadValueLazyDeoptContinuation);
        assembler.generate_for_of_next_load_value_lazy_deopt_continuation_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForOfNextLoadValueLazyDeoptContinuationAssembler {
    pub base: IteratorBuiltinsAssembler,
}

rt::derives!(ForOfNextLoadValueLazyDeoptContinuationAssembler, base: IteratorBuiltinsAssembler);

impl ForOfNextLoadValueLazyDeoptContinuationAssembler {
    pub unsafe fn generate_for_of_next_load_value_lazy_deopt_continuation_impl(&self) {
        let value = self.parameter(
            ForOfNextLoadValueLazyDeoptContinuationDescriptorParameterIndices::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_46_VALUE.p() }),
        );
        self.return_(value);
    }

    #[inline]
    pub unsafe fn destroy(&self) { IteratorBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        IteratorBuiltinsAssembler::construct(self, state);
    }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: ForOfNextLoadValueLazyDeoptContinuationDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }
}

impl rt::Destroy for ForOfNextLoadValueLazyDeoptContinuationAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ForOfNextLoadValueLazyDeoptContinuationAssembler) {
        ForOfNextLoadValueLazyDeoptContinuationAssembler::destroy(&*this)
    }
}

impl Generate {
    /// This builtin creates a FixedArray based on an Iterable and doesn't have a
    /// fast path for anything.
    pub unsafe fn IterableToFixedArrayWithSymbolLookupSlow(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // This builtin creates a FixedArray based on an Iterable and doesn't have a
        // fast path for anything.
        rt::object!(assembler = IterableToFixedArrayWithSymbolLookupSlowAssembler::construct(state));
        state.set_initial_debug_information(
            c"IterableToFixedArrayWithSymbolLookupSlow".p(),
            c"../../src/builtins/builtins-iterator-gen.cc".p(),
            652,
        );
        assembler.emit_builtin_prolog(builtin::IterableToFixedArrayWithSymbolLookupSlow);
        assembler.generate_iterable_to_fixed_array_with_symbol_lookup_slow_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IterableToFixedArrayWithSymbolLookupSlowAssembler {
    pub base: IteratorBuiltinsAssembler,
}

rt::derives!(IterableToFixedArrayWithSymbolLookupSlowAssembler, base: IteratorBuiltinsAssembler);

impl IterableToFixedArrayWithSymbolLookupSlowAssembler {
    pub unsafe fn generate_iterable_to_fixed_array_with_symbol_lookup_slow_impl(&self) {
        let context = self.parameter::<Context>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_61::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_921_VALUE.p() }),
        );
        let iterable = self.parameter::<JSAny>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_61::Iterable,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_10_VALUE.p() }),
        );
        let iterator_fn = TNode::<Object>::from_t_node_js_any(self.get_iterator_method(context, iterable));
        self.tail_call_builtin_with_2_args::<JSAny, Object>(
            builtin::IterableToFixedArray,
            TNode::from_t_node_context(context),
            iterable,
            iterator_fn,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { IteratorBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        IteratorBuiltinsAssembler::construct(self, state);
        // This builtin creates a FixedArray based on an Iterable and doesn't have a
        // fast path for anything.
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_61,
        loc: SourceLocation,
    ) -> TNode<T> {
        // This builtin creates a FixedArray based on an Iterable and doesn't have a
        // fast path for anything.
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

impl rt::Destroy for IterableToFixedArrayWithSymbolLookupSlowAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut IterableToFixedArrayWithSymbolLookupSlowAssembler) {
        IterableToFixedArrayWithSymbolLookupSlowAssembler::destroy(&*this)
    }
}
