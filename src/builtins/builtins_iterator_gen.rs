// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-iterator-gen.cc, src/builtins/builtins-iterator-gen.h

use crate::builtin_definitions::builtin;
use crate::experimental::redline::commands::selftest_selection::Call;
use crate::gen_::torque_generated::csa_types::TorqueStructIteratorRecord;
use crate::gen_::torque_generated::exported_macros_assembler::TorqueGeneratedExportedMacrosAssembler;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::functional::{function_2, function_95};
use crate::lib::initializer_list::initializer_list;
use crate::lib::optional::{NULLOPT, optional};
use crate::lib::source_location::source_location;
use crate::src::builtins::builtins_array_gen;
use crate::src::builtins::builtins::Generate;
use crate::src::builtins::builtins_collections_gen::{
    branch_if_iterable_with_original_key_or_value_map_iterator, branch_if_iterable_with_original_value_set_iterator,
};
use crate::src::builtins::builtins_string_gen::StringBuiltinsAssembler;
use crate::src::builtins::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_1017_VALUE, SOURCE_LOCATION_IMPL_1088_VALUE, SOURCE_LOCATION_IMPL_1196_VALUE,
    SOURCE_LOCATION_IMPL_1206_VALUE, SOURCE_LOCATION_IMPL_1243_VALUE, SOURCE_LOCATION_IMPL_1380_VALUE,
    SOURCE_LOCATION_IMPL_147_VALUE, SOURCE_LOCATION_IMPL_1516_VALUE, SOURCE_LOCATION_IMPL_1557_VALUE,
    SOURCE_LOCATION_IMPL_1588_VALUE, SOURCE_LOCATION_IMPL_160_VALUE, SOURCE_LOCATION_IMPL_1655_VALUE,
    SOURCE_LOCATION_IMPL_1731_VALUE, SOURCE_LOCATION_IMPL_1740_VALUE, SOURCE_LOCATION_IMPL_1789_VALUE,
    SOURCE_LOCATION_IMPL_1818_VALUE, SOURCE_LOCATION_IMPL_1821_VALUE, SOURCE_LOCATION_IMPL_1833_VALUE,
    SOURCE_LOCATION_IMPL_1898_VALUE, SOURCE_LOCATION_IMPL_1919_VALUE, SOURCE_LOCATION_IMPL_1966_VALUE,
    SOURCE_LOCATION_IMPL_1975_VALUE, SOURCE_LOCATION_IMPL_2010_VALUE, SOURCE_LOCATION_IMPL_322_VALUE,
    SOURCE_LOCATION_IMPL_36_VALUE, SOURCE_LOCATION_IMPL_37_VALUE, SOURCE_LOCATION_IMPL_518_VALUE,
    SOURCE_LOCATION_IMPL_554_VALUE, SOURCE_LOCATION_IMPL_566_VALUE, SOURCE_LOCATION_IMPL_679_VALUE,
    SOURCE_LOCATION_IMPL_67_VALUE, SOURCE_LOCATION_IMPL_692_VALUE, SOURCE_LOCATION_IMPL_749_VALUE,
    SOURCE_LOCATION_IMPL_761_VALUE, SOURCE_LOCATION_IMPL_856_VALUE, SOURCE_LOCATION_IMPL_859_VALUE,
    SOURCE_LOCATION_IMPL_885_VALUE, SOURCE_LOCATION_IMPL_917_VALUE, SOURCE_LOCATION_IMPL_96_VALUE,
};
use crate::src::builtins::copies::src::codegen::tnode::PHI_MACHINE_REPRESENTATION_OF_JS_ARRAY;
use crate::src::builtins::growable_fixed_array_gen::GrowableFixedArray;
use crate::src::codegen::code_stub_assembler::CodeStubAssembler;
use crate::src::codegen::define_code_stub_assembler_macros::{bind, bind_2, bind_4};
use crate::src::codegen::interface_descriptors::{
    ArrayIncludesHoleyDoublesDescriptorParameterIndices_40, ArrayIncludesHoleyDoublesDescriptorParameterIndices_41,
    ArrayIncludesHoleyDoublesDescriptorParameterIndices_42, ArrayIncludesHoleyDoublesDescriptorParameterIndices_43,
    ArrayIncludesHoleyDoublesDescriptorParameterIndices_44, ArrayIncludesHoleyDoublesDescriptorParameterIndices_58,
    ArrayIncludesHoleyDoublesDescriptorParameterIndices_59, ArrayIncludesHoleyDoublesDescriptorParameterIndices_63,
    ForOfNextLoadDoneLazyDeoptContinuationDescriptorParameterIndices,
    ForOfNextLoadValueEagerDeoptContinuationDescriptorParameterIndices,
    ForOfNextLoadValueLazyDeoptContinuationDescriptorParameterIndices,
    ForOfNextResultDeoptContinuationDescriptorParameterIndices, GetIteratorStackParameterDescriptorParameterIndices,
    SingleParameterOnStackDescriptorParameterIndices,
};
use crate::src::codegen::tnode::{
    BoolT, Int32T, IntPtrT, IntegralT, PHI_MACHINE_REPRESENTATION_OF_JS_ANY, PHI_MACHINE_REPRESENTATION_OF_OBJECT,
    TNode, TNodeTheHole, Word32T, WordT,
};
use crate::src::common::globals::{BranchHint, GotoHint};
use crate::src::common::message_template::MessageTemplate;
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerCheckedNode, CodeAssemblerLabel, CodeAssemblerLabelType, CodeAssemblerState,
    CodeAssemblerVariable, Parameter, ScopedExceptionHandler, TypedCodeAssemblerVariable, cast_2,
};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::Handle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::contexts::Context;
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_objects::{JSIteratorResult, JSReceiver};
use crate::src::objects::map::Map;
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::InternalizedString;
use crate::src::objects::union::{UnionBigInt_2, UnionHeapNumberBigInt, UnionHeapObject, UnionObject};
use crate::src::runtime::runtime::FunctionId;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratorBuiltinsAssembler {
    pub base: CodeStubAssembler,
}

impl IteratorBuiltinsAssembler {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn iterator_step(
        this: *mut Self,
        context: TNode<Context>,
        iterator: *const TorqueStructIteratorRecord,
        fast_iterator_result_map: optional<TNode<Map>>,
        if_done: *mut CodeAssemblerLabel,
    ) -> TNode<JSReceiver> {
        Self::iterator_step_code_assembler_label(this, context, iterator, if_done, fast_iterator_result_map)
    }

    #[inline]
    pub unsafe fn iterator_complete(
        this: *mut Self,
        context: TNode<Context>,
        iterator: TNode<UnionBigInt_2>,
        fast_iterator_result_map: optional<TNode<Map>>,
        if_done: *mut CodeAssemblerLabel,
    ) {
        Self::iterator_complete_code_assembler_label(this, context, iterator, if_done, fast_iterator_result_map);
    }
}

impl rt::Destroy for IteratorBuiltinsAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut IteratorBuiltinsAssembler) { IteratorBuiltinsAssembler::destroy(this) }
}

impl IteratorBuiltinsAssembler {
    /// Returns object[Symbol.iterator].
    pub unsafe fn get_iterator_method(
        this: *mut Self,
        context: TNode<Context>,
        object: TNode<UnionHeapNumberBigInt>,
    ) -> TNode<UnionHeapNumberBigInt> {
        CodeStubAssembler::get_property(
            this as *mut CodeStubAssembler,
            context,
            object,
            Handle::<Name>::from_handle::<Symbol>(FactoryBase::<Factory>::iterator_symbol(CodeAssembler::factory(
                &raw const (*this).base.base_code_assembler,
            )
                as *mut FactoryBase<Factory>)),
        )
    }

    /// https://tc39.es/ecma262/#sec-getiterator --- never used for
    /// @@asyncIterator.
    pub unsafe fn get_iterator(
        this: *mut Self,
        context: TNode<Context>,
        object: TNode<UnionHeapNumberBigInt>,
    ) -> TorqueStructIteratorRecord {
        let method = TNode::<Object>::from_t_node_js_any(Self::get_iterator_method(this, context, object));
        Self::get_iterator_with_method(this, context, object, method)
    }

    pub unsafe fn get_iterator_with_method(
        this: *mut Self,
        context: TNode<Context>,
        object: TNode<UnionHeapNumberBigInt>,
        method: TNode<Object>,
    ) -> TorqueStructIteratorRecord {
        rt::object!(
            if_not_callable = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        rt::object!(
            if_callable = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                this as *mut CodeStubAssembler,
                TNode::<UnionHeapObject>::from_t_node_object(method),
            )),
            if_not_callable,
            GotoHint::None,
        );
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_callable(
                this as *mut CodeStubAssembler,
                cast_2!(this, method),
            )),
            if_callable,
            if_not_callable,
            BranchHint::None,
        );
        bind!(this, if_not_callable);
        CodeAssembler::call_runtime_object_function_id::<UnionHeapNumberBigInt, Object>(
            &raw mut (*this).base.base_code_assembler,
            FunctionId::ThrowIteratorError,
            TNode::<Object>::from_t_node_context(context),
            object,
        );
        CodeAssembler::unreachable(&raw mut (*this).base.base_code_assembler);
        bind!(this, if_callable);
        {
            let iterator =
                CodeStubAssembler::call_js_any_object(this as *mut CodeStubAssembler, context, method, object);
            rt::object!(
                get_next = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                if_notobject = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::Deferred
                )
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                    this as *mut CodeStubAssembler,
                    TNode::<UnionHeapObject>::from_t_node_js_any(iterator),
                )),
                if_notobject,
                GotoHint::None,
            );
            CodeAssembler::branch_integral_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::js_any_is_not_primitive(
                    this as *mut CodeStubAssembler,
                    <CodeAssemblerCheckedNode<UnionHeapNumberBigInt, true>>::to_heap_object_t_node(
                        &mut CodeAssembler::cast_t_node::<UnionHeapNumberBigInt>(
                            &raw mut (*this).base.base_code_assembler,
                            iterator,
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                )),
                get_next,
                if_notobject,
                BranchHint::None,
            );
            bind!(this, if_notobject);
            CodeAssembler::call_runtime::<Object>(
                &raw mut (*this).base.base_code_assembler,
                FunctionId::ThrowSymbolIteratorInvalid,
                TNode::<Object>::from_t_node_context(context),
            );
            CodeAssembler::unreachable(&raw mut (*this).base.base_code_assembler);
            bind!(this, get_next);
            let next = CodeStubAssembler::get_property(
                this as *mut CodeStubAssembler,
                context,
                iterator,
                Handle::<Name>::from_handle::<InternalizedString>(FactoryBase::<Factory>::next_string::<Isolate>(
                    CodeAssembler::factory(&raw const (*this).base.base_code_assembler) as *mut FactoryBase<Factory>,
                )),
            );
            TorqueStructIteratorRecord { object: TNode::<JSReceiver>::unchecked_cast(iterator.to_node_ptr()), next }
        }
    }

    /// https://tc39.es/ecma262/#sec-iteratorstep
    /// If the iterator is done, goto {if_done}, otherwise returns an iterator
    /// result.
    /// `fast_iterator_result_map` refers to the map for the JSIteratorResult
    /// object, loaded from the native context.
    pub unsafe fn iterator_step_code_assembler_label(
        this: *mut Self,
        context: TNode<Context>,
        iterator: *const TorqueStructIteratorRecord,
        if_done: *mut CodeAssemblerLabel,
        fast_iterator_result_map: optional<TNode<Map>>,
    ) -> TNode<JSReceiver> {
        // iterator_step is used at the top of iterator loops, so check for stack
        // overflow and process pending interrupts here.
        CodeStubAssembler::perform_stack_check(this as *mut CodeStubAssembler, context);
        // 1. a. Let result be ? Invoke(iterator, "next", « »).
        let result = CodeStubAssembler::call_js_any(
            this as *mut CodeStubAssembler,
            context,
            (*iterator).next,
            (*iterator).object,
        );
        // 3. If Type(result) is not Object, throw a TypeError exception.
        rt::object!(
            if_notobject = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        rt::object!(
            return_result = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                this as *mut CodeStubAssembler,
                TNode::<UnionHeapObject>::from_t_node_js_any(result),
            )),
            if_notobject,
            GotoHint::None,
        );
        let heap_object_result = <CodeAssemblerCheckedNode<UnionHeapNumberBigInt, true>>::to_js_any_not_smi_t_node(
            &mut CodeAssembler::cast_t_node::<UnionHeapNumberBigInt>(
                &raw mut (*this).base.base_code_assembler,
                result,
                rt::EMPTY.as_ptr(),
            ),
        );
        let result_map = CodeStubAssembler::load_map(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_js_any_not_smi(heap_object_result),
        );
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::js_any_is_not_primitive_map(
                this as *mut CodeStubAssembler,
                result_map,
            )),
            if_notobject,
            GotoHint::None,
        );
        // iterator_complete
        // 2. Return ToBoolean(? Get(iterResult, "done")).
        Self::iterator_complete_code_assembler_label(
            this,
            context,
            heap_object_result,
            if_done,
            fast_iterator_result_map,
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, return_result);
        bind!(this, if_notobject);
        CodeAssembler::call_runtime_object_function_id::<UnionHeapNumberBigInt, Object>(
            &raw mut (*this).base.base_code_assembler,
            FunctionId::ThrowIteratorResultNotAnObject,
            TNode::<Object>::from_t_node_context(context),
            result,
        );
        CodeAssembler::unreachable(&raw mut (*this).base.base_code_assembler);
        bind!(this, return_result);
        <CodeAssemblerCheckedNode<UnionBigInt_2, true>>::to_js_receiver_t_node(&mut CodeAssembler::cast_t_node::<
            UnionBigInt_2,
        >(
            &raw mut (*this).base.base_code_assembler,
            heap_object_result,
            rt::EMPTY.as_ptr(),
        ))
    }

    /// https://tc39.es/ecma262/#sec-iteratorcomplete
    pub unsafe fn iterator_complete_code_assembler_label(
        this: *mut Self,
        context: TNode<Context>,
        iterator: TNode<UnionBigInt_2>,
        if_done: *mut CodeAssemblerLabel,
        mut fast_iterator_result_map: optional<TNode<Map>>,
    ) {
        rt::object!(
            return_result = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        let result_map = CodeStubAssembler::load_map(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_js_any_not_smi(iterator),
        );
        if fast_iterator_result_map.to_bool() {
            // Fast iterator result case:
            rt::object!(
                if_generic = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            // 4. Return result.
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                    this as *mut CodeStubAssembler,
                    TNode::<UnionObject>::from_t_node_map(result_map),
                    TNode::<UnionObject>::from_t_node_map(*optional::<TNode<Map>>::deref_mut(
                        &raw mut fast_iterator_result_map,
                    )),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_679_VALUE.p() }),
                )),
                if_generic,
                GotoHint::None,
            );
            // 2. Return ToBoolean(? Get(iterResult, "done")).
            let done = CodeStubAssembler::load_object_field(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::from_t_node_js_any_not_smi(iterator),
                JSIteratorResult::DONE_OFFSET as i32,
            );
            CodeStubAssembler::branch_if_to_boolean_is_true(
                this as *mut CodeStubAssembler,
                done,
                if_done,
                return_result,
            );
            bind!(this, if_generic);
        }
        // Generic iterator result case:
        // 2. Return ToBoolean(? Get(iterResult, "done")).
        let done = CodeStubAssembler::get_property(
            this as *mut CodeStubAssembler,
            context,
            TNode::<UnionHeapNumberBigInt>::from_t_node_js_any_not_smi(iterator),
            Handle::<Name>::from_handle::<InternalizedString>(FactoryBase::<Factory>::done_string::<Isolate>(
                CodeAssembler::factory(&raw const (*this).base.base_code_assembler) as *mut FactoryBase<Factory>,
            )),
        );
        CodeStubAssembler::branch_if_to_boolean_is_true(
            this as *mut CodeStubAssembler,
            TNode::<Object>::from_t_node_js_any(done),
            if_done,
            return_result,
        );
        bind!(this, return_result);
    }

    /// https://tc39.es/ecma262/#sec-iteratorvalue
    /// Return the `value` field from an iterator.
    /// `fast_iterator_result_map` refers to the map for the JSIteratorResult
    /// object, loaded from the native context.
    pub unsafe fn iterator_value(
        this: *mut Self,
        context: TNode<Context>,
        result: TNode<JSReceiver>,
        mut fast_iterator_result_map: optional<TNode<Map>>,
    ) -> TNode<UnionHeapNumberBigInt> {
        rt::object!(
            exit = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<UnionHeapNumberBigInt>,
            var_value = TypedCodeAssemblerVariable::<UnionHeapNumberBigInt>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_JS_ANY as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        if fast_iterator_result_map.to_bool() {
            // Fast iterator result case:
            rt::object!(
                if_generic = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            let map = CodeStubAssembler::load_map(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::from_t_node_js_receiver(result),
            );
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                    this as *mut CodeStubAssembler,
                    TNode::<UnionObject>::from_t_node_map(map),
                    TNode::<UnionObject>::from_t_node_map(*optional::<TNode<Map>>::deref_mut(
                        &raw mut fast_iterator_result_map,
                    )),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1516_VALUE.p() }),
                )),
                if_generic,
                GotoHint::None,
            );
            TypedCodeAssemblerVariable::<UnionHeapNumberBigInt>::assign(
                var_value,
                <CodeAssemblerCheckedNode<Object, true>>::to_js_any_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                    &raw mut (*this).base.base_code_assembler,
                    CodeStubAssembler::load_object_field(
                        this as *mut CodeStubAssembler,
                        TNode::<HeapObject>::from_t_node_js_receiver(result),
                        JSIteratorResult::VALUE_OFFSET as i32,
                    ),
                    rt::EMPTY.as_ptr(),
                )),
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, exit);
            bind!(this, if_generic);
        }
        // Generic iterator result case:
        TypedCodeAssemblerVariable::<UnionHeapNumberBigInt>::assign(
            var_value,
            CodeStubAssembler::get_property(
                this as *mut CodeStubAssembler,
                context,
                TNode::<UnionHeapNumberBigInt>::from_t_node_js_receiver(result),
                Handle::<Name>::from_handle::<InternalizedString>(FactoryBase::<Factory>::value_string(
                    CodeAssembler::factory(&raw const (*this).base.base_code_assembler) as *mut FactoryBase<Factory>,
                )),
            ),
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, exit);
        bind!(this, exit);
        TypedCodeAssemblerVariable::<UnionHeapNumberBigInt>::value(var_value)
    }

    pub unsafe fn iterate(
        this: *mut Self,
        context: TNode<Context>,
        iterable: TNode<UnionHeapNumberBigInt>,
        func: *mut function_95,
        merged_variables: initializer_list<*mut CodeAssemblerVariable>,
    ) {
        Self::iterate_object(
            this,
            context,
            iterable,
            TNode::<Object>::from_t_node_js_any(Self::get_iterator_method(this, context, iterable)),
            &mut rt::scoped(function_95::new_copy(func)).0,
            merged_variables,
        );
    }

    pub unsafe fn iterate_object(
        this: *mut Self,
        context: TNode<Context>,
        iterable: TNode<UnionHeapNumberBigInt>,
        iterable_fn: TNode<Object>,
        func: *mut function_95,
        merged_variables: initializer_list<*mut CodeAssemblerVariable>,
    ) {
        {
            rt::temp!(t, function_2<TNode<BoolT>>);
            rt::temp!(t_2, function_95);
            function_2::<TNode<BoolT>>::construct::<IteratorBuiltinsAssemblerIterateClosure>(
                t.p(),
                IteratorBuiltinsAssemblerIterateClosure { this_: this },
            );
            Self::iterate_object_fn(
                this,
                context,
                iterable,
                iterable_fn,
                t.live(),
                {
                    *t_2.p() = function_95::new_copy(func);
                    t_2.live()
                },
                merged_variables,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratorBuiltinsAssemblerIterateClosure {
    pub this_: *mut IteratorBuiltinsAssembler,
}

impl IteratorBuiltinsAssemblerIterateClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<BoolT> {
        CodeAssembler::int32_true_constant(&raw mut (*(*this).this_).base.base_code_assembler)
    }
}

impl Call<TNode<BoolT>, 0> for IteratorBuiltinsAssemblerIterateClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<BoolT> { IteratorBuiltinsAssemblerIterateClosure::call(this) }
}

impl IteratorBuiltinsAssembler {
    pub unsafe fn iterate_object_fn(
        this: *mut Self,
        context: TNode<Context>,
        iterable: TNode<UnionHeapNumberBigInt>,
        iterable_fn: TNode<Object>,
        condition: *mut function_2<TNode<BoolT>>,
        func: *mut function_95,
        merged_variables: initializer_list<*mut CodeAssemblerVariable>,
    ) {
        rt::object!(
            done = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            early_break = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        let iterator_record = Self::get_iterator_with_method(this, context, iterable, iterable_fn);
        rt::object!(
            if_exception = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_exception = TypedCodeAssemblerVariable::<Object>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        rt::object!(
            loop_start = CodeAssemblerLabel::construct_with_vars(
                &raw mut (*this).base.base_code_assembler,
                merged_variables,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, loop_start);
        bind!(this, loop_start);
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(function_2::<TNode<BoolT>>::call(condition)),
            early_break,
            GotoHint::None,
        );
        let next = Self::iterator_step_code_assembler_label(
            this,
            context,
            &raw const iterator_record,
            done,
            optional::<TNode<Map>>::from_nullopt_t(NULLOPT),
        );
        let next_value = TNode::<Object>::from_t_node_js_any(Self::iterator_value(
            this,
            context,
            next,
            optional::<TNode<Map>>::from_nullopt_t(NULLOPT),
        ));
        {
            rt::object!(
                handler = ScopedExceptionHandler::construct_code_assembler_label(
                    &raw mut (*this).base.base_code_assembler,
                    if_exception,
                    var_exception
                )
            );
            function_95::call(func, next_value);
        }
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, loop_start);
        if CodeAssemblerLabel::is_used(early_break) {
            bind!(this, early_break);
            TorqueGeneratedExportedMacrosAssembler::IteratorClose(
                &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                context,
                iterator_record,
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, done);
        }
        if CodeAssemblerLabel::is_used(if_exception) {
            bind!(this, if_exception);
            let message = TNode::<HeapObject>::from_t_node_the_hole_union(CodeStubAssembler::get_pending_message(
                this as *mut CodeStubAssembler,
            ));
            CodeStubAssembler::set_pending_message(
                this as *mut CodeStubAssembler,
                TNodeTheHole::from_t_node_the_hole_read_only(CodeStubAssembler::the_hole_constant(
                    this as *mut CodeStubAssembler,
                )),
            );
            TorqueGeneratedExportedMacrosAssembler::IteratorCloseOnException(
                &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                context,
                iterator_record.object,
            );
            CodeAssembler::call_runtime_function_id_object::<HeapObject>(
                &raw mut (*this).base.base_code_assembler,
                FunctionId::ReThrowWithMessage,
                TNode::<Object>::from_t_node_context(context),
                TypedCodeAssemblerVariable::<Object>::value(var_exception),
                message,
            );
            CodeAssembler::unreachable(&raw mut (*this).base.base_code_assembler);
        }
        bind!(this, done);
    }

    /// https://tc39.es/ecma262/#sec-iterabletolist
    /// Build a JSArray by iterating over {iterable} using {iterator_fn},
    /// following the ECMAscript operation with the same name.
    pub unsafe fn iterable_to_list(
        this: *mut Self,
        context: TNode<Context>,
        iterable: TNode<UnionHeapNumberBigInt>,
        iterator_fn: TNode<Object>,
    ) -> TNode<JSArray> {
        rt::object!(
            values = GrowableFixedArray::construct(CodeAssembler::state(&raw mut (*this).base.base_code_assembler))
        );
        Self::fill_fixed_array_from_iterable(this, context, iterable, iterator_fn, values);
        GrowableFixedArray::to_js_array(values, context)
    }

    pub unsafe fn iterable_to_fixed_array(
        this: *mut Self,
        context: TNode<Context>,
        iterable: TNode<UnionHeapNumberBigInt>,
        iterator_fn: TNode<Object>,
    ) -> TNode<FixedArray> {
        rt::object!(
            values = GrowableFixedArray::construct(CodeAssembler::state(&raw mut (*this).base.base_code_assembler))
        );
        Self::fill_fixed_array_from_iterable(this, context, iterable, iterator_fn, values);
        let new_array = GrowableFixedArray::to_fixed_array(values);
        new_array
    }

    pub unsafe fn fill_fixed_array_from_iterable(
        this: *mut Self,
        context: TNode<Context>,
        iterable: TNode<UnionHeapNumberBigInt>,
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
            rt::temp!(t, function_95);
            function_95::construct::<FillFixedArrayFromIterableClosure>(
                t.p(),
                FillFixedArrayFromIterableClosure { values: &raw mut values },
            );
            Self::iterate_object(
                this,
                context,
                iterable,
                iterator_fn,
                t.live(),
                initializer_list::<*mut CodeAssemblerVariable> {
                    __begin: &[
                        GrowableFixedArray::var_array(values) as *mut CodeAssemblerVariable,
                        GrowableFixedArray::var_capacity(values) as *mut CodeAssemblerVariable,
                        GrowableFixedArray::var_length(values) as *mut CodeAssemblerVariable,
                    ] as *const [*mut CodeAssemblerVariable; 3]
                        as *const *mut CodeAssemblerVariable,
                    __size: 3,
                },
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FillFixedArrayFromIterableClosure {
    pub values: *mut *mut GrowableFixedArray,
}

impl FillFixedArrayFromIterableClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, value: TNode<Object>) {
        // Handled by Iterate:
        //  a. Set next to ? IteratorStep(iteratorRecord).
        //  b. If next is not false, then
        //   i. Let nextValue be ? IteratorValue(next).

        //   ii. Append nextValue to the end of the List values.
        GrowableFixedArray::push(*(*this).values, value);
    }
}

impl builtins_array_gen::Call<TNode<Object>, ()> for FillFixedArrayFromIterableClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, value: TNode<Object>) { FillFixedArrayFromIterableClosure::call(this, value) }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-iterabletolist
    pub unsafe fn IterableToList(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-iterabletolist
        rt::object!(assembler = IterableToListAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"IterableToList".as_ptr(),
            c"../../src/builtins/builtins-iterator-gen.cc".as_ptr(),
            265,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::IterableToList);
        IterableToListAssembler::generate_iterable_to_list_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IterableToListAssembler {
    pub base: IteratorBuiltinsAssembler,
}

impl IterableToListAssembler {
    pub unsafe fn generate_iterable_to_list_impl(this: *mut Self) {
        let context = Self::parameter::<Context>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_43::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1380_VALUE.p() }),
        );
        let iterable = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_43::Iterable,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_692_VALUE.p() }),
        );
        let iterator_fn = Self::parameter::<Object>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_43::IteratorFn,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_749_VALUE.p() }),
        );
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_js_array(IteratorBuiltinsAssembler::iterable_to_list(
                this as *mut IteratorBuiltinsAssembler,
                context,
                iterable,
                iterator_fn,
            )),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        IteratorBuiltinsAssembler::destroy(this as *mut IteratorBuiltinsAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        IteratorBuiltinsAssembler::construct(this as *mut IteratorBuiltinsAssembler, state);
        // https://tc39.es/ecma262/#sec-iterabletolist
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_43,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        // https://tc39.es/ecma262/#sec-iterabletolist
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }
}

impl rt::Destroy for IterableToListAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut IterableToListAssembler) { IterableToListAssembler::destroy(this) }
}

impl Generate {
    pub unsafe fn IterableToFixedArray(state: *mut CodeAssemblerState) {
        rt::object!(assembler = IterableToFixedArrayAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"IterableToFixedArray".as_ptr(),
            c"../../src/builtins/builtins-iterator-gen.cc".as_ptr(),
            273,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::IterableToFixedArray);
        IterableToFixedArrayAssembler::generate_iterable_to_fixed_array_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IterableToFixedArrayAssembler {
    pub base: IteratorBuiltinsAssembler,
}

impl IterableToFixedArrayAssembler {
    pub unsafe fn generate_iterable_to_fixed_array_impl(this: *mut Self) {
        let context = Self::parameter::<Context>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_40::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_856_VALUE.p() }),
        );
        let iterable = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_40::Iterable,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_566_VALUE.p() }),
        );
        let iterator_fn = Self::parameter::<Object>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_40::IteratorFn,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1833_VALUE.p() }),
        );
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_fixed_array(IteratorBuiltinsAssembler::iterable_to_fixed_array(
                this as *mut IteratorBuiltinsAssembler,
                context,
                iterable,
                iterator_fn,
            )),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        IteratorBuiltinsAssembler::destroy(this as *mut IteratorBuiltinsAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        IteratorBuiltinsAssembler::construct(this as *mut IteratorBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_40,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }
}

impl rt::Destroy for IterableToFixedArrayAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut IterableToFixedArrayAssembler) { IterableToFixedArrayAssembler::destroy(this) }
}

impl Generate {
    pub unsafe fn IterableToFixedArrayForWasm(state: *mut CodeAssemblerState) {
        rt::object!(assembler = IterableToFixedArrayForWasmAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"IterableToFixedArrayForWasm".as_ptr(),
            c"../../src/builtins/builtins-iterator-gen.cc".as_ptr(),
            282,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::IterableToFixedArrayForWasm);
        IterableToFixedArrayForWasmAssembler::generate_iterable_to_fixed_array_for_wasm_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IterableToFixedArrayForWasmAssembler {
    pub base: IteratorBuiltinsAssembler,
}

impl IterableToFixedArrayForWasmAssembler {
    pub unsafe fn generate_iterable_to_fixed_array_for_wasm_impl(this: *mut Self) {
        let context = Self::parameter::<Context>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_41::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1919_VALUE.p() }),
        );
        let iterable = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_41::Iterable,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1731_VALUE.p() }),
        );
        let expected_length = Self::parameter::<Smi>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_41::ExpectedLength,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_160_VALUE.p() }),
        );
        let iterator_fn = TNode::<Object>::from_t_node_js_any(IteratorBuiltinsAssembler::get_iterator_method(
            this as *mut IteratorBuiltinsAssembler,
            context,
            iterable,
        ));
        rt::object!(
            values =
                GrowableFixedArray::construct(CodeAssembler::state(&raw mut (*this).base.base.base_code_assembler))
        );
        rt::object!(
            done = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        IteratorBuiltinsAssembler::fill_fixed_array_from_iterable(
            this as *mut IteratorBuiltinsAssembler,
            context,
            iterable,
            iterator_fn,
            values,
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word_equal(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<WordT>::from_t_node_int_ptr_t(CodeStubAssembler::positive_smi_untag(
                    &raw mut (*this).base.base,
                    expected_length,
                )),
                TNode::<WordT>::from_t_node_int_ptr_t(TypedCodeAssemblerVariable::<IntPtrT>::value(
                    GrowableFixedArray::var_length(values),
                )),
            )),
            done,
            GotoHint::None,
        );
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            CodeAssembler::call_runtime_object_function_id::<Smi, Object>(
                &raw mut (*this).base.base.base_code_assembler,
                FunctionId::ThrowTypeError,
                TNode::<Object>::from_t_node_context(context),
                CodeAssembler::smi_constant_message_template(
                    &raw mut (*this).base.base.base_code_assembler,
                    MessageTemplate::WasmTrapMultiReturnLengthMismatch,
                ),
            ),
        );
        bind_2!(this, done);
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_fixed_array(TypedCodeAssemblerVariable::<FixedArray>::value(
                GrowableFixedArray::var_array(values),
            )),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        IteratorBuiltinsAssembler::destroy(this as *mut IteratorBuiltinsAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        IteratorBuiltinsAssembler::construct(this as *mut IteratorBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_41,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }
}

impl rt::Destroy for IterableToFixedArrayForWasmAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut IterableToFixedArrayForWasmAssembler) {
        IterableToFixedArrayForWasmAssembler::destroy(this)
    }
}

impl IteratorBuiltinsAssembler {
    /// Currently at https://tc39.es/proposal-intl-list-format/
    /// https://tc39.es/ecma262/#sec-createstringlistfromiterable
    pub unsafe fn string_list_from_iterable(
        this: *mut Self,
        mut context: TNode<Context>,
        iterable: TNode<UnionHeapNumberBigInt>,
    ) -> TNode<FixedArray> {
        rt::object!(
            done = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            list = GrowableFixedArray::construct(CodeAssembler::state(&raw mut (*this).base.base_code_assembler))
        );
        // 1. If iterable is undefined, then
        //   a. Return a new empty List.
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_undefined(
                this as *mut CodeStubAssembler,
                TNode::<Object>::from_t_node_js_any(iterable),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1557_VALUE.p() }),
            )),
            done,
            GotoHint::None,
        );
        // 2. Let iteratorRecord be ? GetIterator(items) (handled by Iterate).

        // 3. Let list be a new empty List.

        // 4. Let next be true (handled by Iterate).
        // 5. Repeat, while next is not false (handled by Iterate).
        {
            rt::temp!(t, function_95);
            Self::iterate(
                this,
                context,
                iterable,
                {
                    function_95::construct::<StringListFromIterableClosure>(
                        t.p(),
                        StringListFromIterableClosure { this_: this, list, context: &raw mut context },
                    );
                    t.live()
                },
                initializer_list::<*mut CodeAssemblerVariable> {
                    __begin: &[
                        GrowableFixedArray::var_array(list) as *mut CodeAssemblerVariable,
                        GrowableFixedArray::var_length(list) as *mut CodeAssemblerVariable,
                        GrowableFixedArray::var_capacity(list) as *mut CodeAssemblerVariable,
                    ] as *const [*mut CodeAssemblerVariable; 3]
                        as *const *mut CodeAssemblerVariable,
                    __size: 3,
                },
            );
        }
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, done);
        bind!(this, done);
        // 6. Return list.
        GrowableFixedArray::to_fixed_array(list)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringListFromIterableClosure {
    pub this_: *mut IteratorBuiltinsAssembler,
    ///   iii. Append nextValue to the end of the List list.
    pub list: *mut GrowableFixedArray,
    pub context: *mut TNode<Context>,
}

impl StringListFromIterableClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, next_value: TNode<Object>) {
        // Handled by Iterate:
        //  a. Set next to ? IteratorStep(iteratorRecord).
        //  b. If next is not false, then
        //   i. Let nextValue be ? IteratorValue(next).

        //   ii. If Type(nextValue) is not String, then
        rt::object!(
            if_isnotstringtype = CodeAssemblerLabel::construct(
                &raw mut (*(*this).this_).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        rt::object!(
            loop_body_end = CodeAssemblerLabel::construct(
                &raw mut (*(*this).this_).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeAssembler::goto_if(
            &raw mut (*(*this).this_).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                (*this).this_ as *mut CodeStubAssembler,
                TNode::<UnionHeapObject>::from_t_node_object(next_value),
            )),
            if_isnotstringtype,
            GotoHint::None,
        );
        let next_value_type = CodeStubAssembler::load_instance_type(
            (*this).this_ as *mut CodeStubAssembler,
            <CodeAssemblerCheckedNode<Object, true>>::to_heap_object_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*(*this).this_).base.base_code_assembler,
                next_value,
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::goto_if_not(
            &raw mut (*(*this).this_).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_string_instance_type(
                (*this).this_ as *mut CodeStubAssembler,
                TNode::<Int32T>::from_t_node_uint16_t(next_value_type),
            )),
            if_isnotstringtype,
            GotoHint::None,
        );
        //   iii. Append nextValue to the end of the List list.
        GrowableFixedArray::push((*this).list, next_value);
        CodeAssembler::goto(&raw mut (*(*this).this_).base.base_code_assembler, loop_body_end);
        // 5.b.ii
        bind_4!(this, if_isnotstringtype);
        // 1. Let error be ThrowCompletion(a newly created TypeError object).

        CodeAssembler::call_runtime_function_id_2::<Smi, Object>(
            &raw mut (*(*this).this_).base.base_code_assembler,
            FunctionId::ThrowTypeError,
            TNode::<Object>::from_t_node_context(*(*this).context),
            CodeAssembler::smi_constant_message_template(
                &raw mut (*(*this).this_).base.base_code_assembler,
                MessageTemplate::IterableYieldedNonString,
            ),
            next_value,
        );
        // 2. Return ? IteratorClose(iteratorRecord, error). (handled by
        // Iterate).
        CodeAssembler::unreachable(&raw mut (*(*this).this_).base.base_code_assembler);
        bind_4!(this, loop_body_end);
    }
}

impl builtins_array_gen::Call<TNode<Object>, ()> for StringListFromIterableClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, next_value: TNode<Object>) {
        StringListFromIterableClosure::call(this, next_value)
    }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-createstringlistfromiterable
    pub unsafe fn StringListFromIterable(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-createstringlistfromiterable
        rt::object!(assembler = StringListFromIterableAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"StringListFromIterable".as_ptr(),
            c"../../src/builtins/builtins-iterator-gen.cc".as_ptr(),
            363,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::StringListFromIterable);
        StringListFromIterableAssembler::generate_string_list_from_iterable_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringListFromIterableAssembler {
    pub base: IteratorBuiltinsAssembler,
}

impl StringListFromIterableAssembler {
    pub unsafe fn generate_string_list_from_iterable_impl(this: *mut Self) {
        let context = Self::parameter::<Context>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_63::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1206_VALUE.p() }),
        );
        let iterable = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_63::Iterable,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1821_VALUE.p() }),
        );
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_fixed_array(IteratorBuiltinsAssembler::string_list_from_iterable(
                this as *mut IteratorBuiltinsAssembler,
                context,
                iterable,
            )),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        IteratorBuiltinsAssembler::destroy(this as *mut IteratorBuiltinsAssembler);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_63,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        // https://tc39.es/ecma262/#sec-createstringlistfromiterable
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        IteratorBuiltinsAssembler::construct(this as *mut IteratorBuiltinsAssembler, state);
        // https://tc39.es/ecma262/#sec-createstringlistfromiterable
    }
}

impl rt::Destroy for StringListFromIterableAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StringListFromIterableAssembler) { StringListFromIterableAssembler::destroy(this) }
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
        rt::object!(assembler = IterableToListMayPreserveHolesAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"IterableToListMayPreserveHoles".as_ptr(),
            c"../../src/builtins/builtins-iterator-gen.cc".as_ptr(),
            380,
        );
        CodeStubAssembler::emit_builtin_prolog(
            &raw mut (*assembler).base.base,
            builtin::IterableToListMayPreserveHoles,
        );
        IterableToListMayPreserveHolesAssembler::generate_iterable_to_list_may_preserve_holes_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IterableToListMayPreserveHolesAssembler {
    pub base: IteratorBuiltinsAssembler,
}

impl IterableToListMayPreserveHolesAssembler {
    pub unsafe fn generate_iterable_to_list_may_preserve_holes_impl(this: *mut Self) {
        let context = Self::parameter::<Context>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_44::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_37_VALUE.p() }),
        );
        let iterable = Self::parameter::<Object>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_44::Iterable,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1243_VALUE.p() }),
        );
        let iterator_fn = Self::parameter::<Object>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_44::IteratorFn,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1898_VALUE.p() }),
        );
        rt::object!(
            slow_path = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(
                TorqueGeneratedExportedMacrosAssembler::IsFastJSArrayWithNoCustomIteration(
                    &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
                    context,
                    iterable,
                ),
            ),
            slow_path,
            GotoHint::None,
        );
        // The fast path will copy holes to the new array.
        CodeAssembler::tail_call_builtin_object::<Object>(
            &raw mut (*this).base.base.base_code_assembler,
            builtin::CloneFastJSArray,
            TNode::<Object>::from_t_node_context(context),
            iterable,
        );
        bind_2!(this, slow_path);
        CodeAssembler::tail_call_builtin_builtin::<Object, Object>(
            &raw mut (*this).base.base.base_code_assembler,
            builtin::IterableToList,
            TNode::<Object>::from_t_node_context(context),
            iterable,
            iterator_fn,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        IteratorBuiltinsAssembler::destroy(this as *mut IteratorBuiltinsAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        IteratorBuiltinsAssembler::construct(this as *mut IteratorBuiltinsAssembler, state);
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
        this: *mut Self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_44,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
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
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }
}

impl rt::Destroy for IterableToListMayPreserveHolesAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut IterableToListMayPreserveHolesAssembler) {
        IterableToListMayPreserveHolesAssembler::destroy(this)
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
        // This builtin always returns a new JSArray and is thus safe to use even in the
        // presence of code that may call back into user-JS. This builtin will take the
        // fast path if the iterable is a fast array and the Array prototype and the
        // Symbol.iterator is untouched. The fast path skips the iterator and copies the
        // backing store to the new array. Note that if the array has holes, the holes
        // will be converted to undefined values in the new array (unlike
        // IterableToListMayPreserveHoles builtin).
        rt::object!(assembler = IterableToListConvertHolesAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"IterableToListConvertHoles".as_ptr(),
            c"../../src/builtins/builtins-iterator-gen.cc".as_ptr(),
            403,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::IterableToListConvertHoles);
        IterableToListConvertHolesAssembler::generate_iterable_to_list_convert_holes_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IterableToListConvertHolesAssembler {
    pub base: IteratorBuiltinsAssembler,
}

impl IterableToListConvertHolesAssembler {
    pub unsafe fn generate_iterable_to_list_convert_holes_impl(this: *mut Self) {
        let context = Self::parameter::<Context>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_42::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1588_VALUE.p() }),
        );
        let iterable = Self::parameter::<Object>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_42::Iterable,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1088_VALUE.p() }),
        );
        let iterator_fn = Self::parameter::<Object>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_42::IteratorFn,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_859_VALUE.p() }),
        );
        rt::object!(
            slow_path = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(
                TorqueGeneratedExportedMacrosAssembler::IsFastJSArrayWithNoCustomIteration(
                    &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
                    context,
                    iterable,
                ),
            ),
            slow_path,
            GotoHint::None,
        );
        // The fast path will convert holes to undefined values in the new array.
        CodeAssembler::tail_call_builtin_object::<Object>(
            &raw mut (*this).base.base.base_code_assembler,
            builtin::CloneFastJSArrayFillingHoles,
            TNode::<Object>::from_t_node_context(context),
            iterable,
        );
        bind_2!(this, slow_path);
        CodeAssembler::tail_call_builtin_builtin::<Object, Object>(
            &raw mut (*this).base.base.base_code_assembler,
            builtin::IterableToList,
            TNode::<Object>::from_t_node_context(context),
            iterable,
            iterator_fn,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        IteratorBuiltinsAssembler::destroy(this as *mut IteratorBuiltinsAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        IteratorBuiltinsAssembler::construct(this as *mut IteratorBuiltinsAssembler, state);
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
        this: *mut Self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_42,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        // This builtin always returns a new JSArray and is thus safe to use even in the
        // presence of code that may call back into user-JS. This builtin will take the
        // fast path if the iterable is a fast array and the Array prototype and the
        // Symbol.iterator is untouched. The fast path skips the iterator and copies the
        // backing store to the new array. Note that if the array has holes, the holes
        // will be converted to undefined values in the new array (unlike
        // IterableToListMayPreserveHoles builtin).
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }
}

impl rt::Destroy for IterableToListConvertHolesAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut IterableToListConvertHolesAssembler) {
        IterableToListConvertHolesAssembler::destroy(this)
    }
}

impl IteratorBuiltinsAssembler {
    pub unsafe fn fast_iterable_to_list_js_array(
        this: *mut Self,
        context: TNode<Context>,
        maybe_iterable: TNode<UnionHeapNumberBigInt>,
        var_result: *mut TypedCodeAssemblerVariable<JSArray>,
        slow: *mut CodeAssemblerLabel,
    ) {
        rt::object!(
            done = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeStubAssembler::goto_if_force_slow_path(this as *mut CodeStubAssembler, slow);
        // Always call the `next()` builtins when the debugger is
        // active, to ensure we capture side-effects correctly.
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_debug_active(this as *mut CodeStubAssembler)),
            slow,
            GotoHint::None,
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                this as *mut CodeStubAssembler,
                TNode::<UnionHeapObject>::from_t_node_js_any(maybe_iterable),
            )),
            slow,
            GotoHint::None,
        );
        let iterable = <CodeAssemblerCheckedNode<UnionHeapNumberBigInt, true>>::to_js_any_not_smi_t_node(
            &mut CodeAssembler::cast_t_node::<UnionHeapNumberBigInt>(
                &raw mut (*this).base.base_code_assembler,
                maybe_iterable,
                rt::EMPTY.as_ptr(),
            ),
        );
        // Check FastJSArrayForReadWithNoCustomIteration case.
        {
            rt::object!(
                check_next = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(
                    TorqueGeneratedExportedMacrosAssembler::IsFastJSArrayForReadWithNoCustomIteration(
                        &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                        context,
                        TNode::<Object>::from_t_node_js_any_not_smi(iterable),
                    ),
                ),
                check_next,
                GotoHint::None,
            );
            // Fast path for fast JSArray.
            TypedCodeAssemblerVariable::<JSArray>::assign(
                var_result,
                <CodeAssemblerCheckedNode<Object, true>>::to_js_array_t_node(
                    &mut CodeAssembler::cast_t_node::<Object>(
                        &raw mut (*this).base.base_code_assembler,
                        CodeAssembler::call_builtin_object::<UnionBigInt_2>(
                            &raw mut (*this).base.base_code_assembler,
                            builtin::CloneFastJSArrayFillingHoles,
                            TNode::<Object>::from_t_node_context(context),
                            iterable,
                        ),
                        rt::EMPTY.as_ptr(),
                    ),
                ),
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, done);
            bind!(this, check_next);
        }
        // Check StringPrimitiveWithNoCustomIteration case.
        {
            rt::object!(
                if_fast = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                check_next = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                string_assembler =
                    StringBuiltinsAssembler::construct(CodeAssembler::state(&raw mut (*this).base.base_code_assembler))
            );
            StringBuiltinsAssembler::branch_if_string_primitive_with_no_custom_iteration(
                string_assembler,
                iterable,
                if_fast,
                check_next,
            );
            bind!(this, if_fast);
            let length = CodeStubAssembler::load_string_length_as_word32(
                this as *mut CodeStubAssembler,
                <CodeAssemblerCheckedNode<UnionBigInt_2, true>>::to_string_t_node(&mut CodeAssembler::cast_t_node::<
                    UnionBigInt_2,
                >(
                    &raw mut (*this).base.base_code_assembler,
                    iterable,
                    rt::EMPTY.as_ptr(),
                )),
            );
            // Use string length as conservative approximation of number of
            // codepoints.
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::uint32_greater_than(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<Word32T>::from_t_node_uint32_t(length),
                    TNode::<Word32T>::from_t_node_uint32_t(CodeAssembler::uint32_constant(
                        &raw mut (*this).base.base_code_assembler,
                        JSArray::MAX_FAST_ARRAY_LENGTH,
                    )),
                )),
                slow,
                GotoHint::None,
            );
            TypedCodeAssemblerVariable::<JSArray>::assign(
                var_result,
                <CodeAssemblerCheckedNode<Object, true>>::to_js_array_t_node(
                    &mut CodeAssembler::cast_t_node::<Object>(
                        &raw mut (*this).base.base_code_assembler,
                        CodeAssembler::call_builtin_object::<UnionBigInt_2>(
                            &raw mut (*this).base.base_code_assembler,
                            builtin::StringToList,
                            TNode::<Object>::from_t_node_context(context),
                            iterable,
                        ),
                        rt::EMPTY.as_ptr(),
                    ),
                ),
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, done);
            bind!(this, check_next);
        }
        // Check FastIterableToListInterceptor case.
        {
            rt::object!(
                if_fast = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                check_next = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            CodeStubAssembler::branch_if_fast_iterable_to_list_interceptor(
                this as *mut CodeStubAssembler,
                iterable,
                if_fast,
                check_next,
            );
            bind!(this, if_fast);
            let result = CodeAssembler::call_runtime_object_function_id::<UnionBigInt_2, Object>(
                &raw mut (*this).base.base_code_assembler,
                FunctionId::IterableToListWithInterceptor,
                TNode::<Object>::from_t_node_context(context),
                iterable,
            );
            TypedCodeAssemblerVariable::<JSArray>::assign(
                var_result,
                <CodeAssemblerCheckedNode<Object, true>>::to_js_array_t_node(
                    &mut CodeAssembler::cast_t_node::<Object>(
                        &raw mut (*this).base.base_code_assembler,
                        result,
                        rt::EMPTY.as_ptr(),
                    ),
                ),
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, done);
            bind!(this, check_next);
        }
        // Check IterableWithOriginalKeyOrValueMapIterator case.
        {
            rt::object!(
                if_fast = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                check_next = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            branch_if_iterable_with_original_key_or_value_map_iterator(
                CodeAssembler::state(&raw mut (*this).base.base_code_assembler),
                TNode::<Object>::from_t_node_js_any_not_smi(iterable),
                context,
                if_fast,
                check_next,
            );
            bind!(this, if_fast);
            TypedCodeAssemblerVariable::<JSArray>::assign(
                var_result,
                <CodeAssemblerCheckedNode<Object, true>>::to_js_array_t_node(
                    &mut CodeAssembler::cast_t_node::<Object>(
                        &raw mut (*this).base.base_code_assembler,
                        CodeAssembler::call_builtin_object::<UnionBigInt_2>(
                            &raw mut (*this).base.base_code_assembler,
                            builtin::MapIteratorToList,
                            TNode::<Object>::from_t_node_context(context),
                            iterable,
                        ),
                        rt::EMPTY.as_ptr(),
                    ),
                ),
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, done);
            bind!(this, check_next);
        }
        // Check IterableWithOriginalValueSetIterator case.
        {
            rt::object!(
                if_fast = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                check_next = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            branch_if_iterable_with_original_value_set_iterator(
                CodeAssembler::state(&raw mut (*this).base.base_code_assembler),
                TNode::<Object>::from_t_node_js_any_not_smi(iterable),
                context,
                if_fast,
                check_next,
            );
            bind!(this, if_fast);
            TypedCodeAssemblerVariable::<JSArray>::assign(
                var_result,
                <CodeAssemblerCheckedNode<Object, true>>::to_js_array_t_node(
                    &mut CodeAssembler::cast_t_node::<Object>(
                        &raw mut (*this).base.base_code_assembler,
                        CodeAssembler::call_builtin_object::<UnionBigInt_2>(
                            &raw mut (*this).base.base_code_assembler,
                            builtin::SetOrSetIteratorToList,
                            TNode::<Object>::from_t_node_context(context),
                            iterable,
                        ),
                        rt::EMPTY.as_ptr(),
                    ),
                ),
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, done);
            bind!(this, check_next);
        }
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, slow);
        bind!(this, done);
    }

    pub unsafe fn fast_iterable_to_list(
        this: *mut Self,
        context: TNode<Context>,
        iterable: TNode<UnionHeapNumberBigInt>,
        slow: *mut CodeAssemblerLabel,
    ) -> TNode<JSArray> {
        rt::object!(
            TypedCodeAssemblerVariable<JSArray>,
            var_fast_result = TypedCodeAssemblerVariable::<JSArray>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_JS_ARRAY as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        Self::fast_iterable_to_list_js_array(this, context, iterable, var_fast_result, slow);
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
        rt::object!(assembler = IterableToListWithSymbolLookupAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"IterableToListWithSymbolLookup".as_ptr(),
            c"../../src/builtins/builtins-iterator-gen.cc".as_ptr(),
            536,
        );
        CodeStubAssembler::emit_builtin_prolog(
            &raw mut (*assembler).base.base,
            builtin::IterableToListWithSymbolLookup,
        );
        IterableToListWithSymbolLookupAssembler::generate_iterable_to_list_with_symbol_lookup_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IterableToListWithSymbolLookupAssembler {
    pub base: IteratorBuiltinsAssembler,
}

impl IterableToListWithSymbolLookupAssembler {
    pub unsafe fn generate_iterable_to_list_with_symbol_lookup_impl(this: *mut Self) {
        let context = Self::parameter::<Context>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_59::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_885_VALUE.p() }),
        );
        let iterable = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_59::Iterable,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_96_VALUE.p() }),
        );
        rt::object!(
            slow_path = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeStubAssembler::goto_if_force_slow_path(&raw mut (*this).base.base, slow_path);
        rt::object!(
            TypedCodeAssemblerVariable<JSArray>,
            var_result = TypedCodeAssemblerVariable::<JSArray>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_JS_ARRAY as u8 },
            >(&raw mut (*this).base.base.base_code_assembler)
        );
        IteratorBuiltinsAssembler::fast_iterable_to_list_js_array(
            this as *mut IteratorBuiltinsAssembler,
            context,
            iterable,
            var_result,
            slow_path,
        );
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_js_array(TypedCodeAssemblerVariable::<JSArray>::value(var_result)),
        );
        bind_2!(this, slow_path);
        let iterator_fn = TNode::<Object>::from_t_node_js_any(IteratorBuiltinsAssembler::get_iterator_method(
            this as *mut IteratorBuiltinsAssembler,
            context,
            iterable,
        ));
        CodeAssembler::tail_call_builtin_builtin::<UnionHeapNumberBigInt, Object>(
            &raw mut (*this).base.base.base_code_assembler,
            builtin::IterableToList,
            TNode::<Object>::from_t_node_context(context),
            iterable,
            iterator_fn,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        IteratorBuiltinsAssembler::destroy(this as *mut IteratorBuiltinsAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        IteratorBuiltinsAssembler::construct(this as *mut IteratorBuiltinsAssembler, state);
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
        this: *mut Self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_59,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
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
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }
}

impl rt::Destroy for IterableToListWithSymbolLookupAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut IterableToListWithSymbolLookupAssembler) {
        IterableToListWithSymbolLookupAssembler::destroy(this)
    }
}

impl Generate {
    pub unsafe fn GetIteratorWithFeedbackLazyDeoptContinuation(state: *mut CodeAssemblerState) {
        rt::object!(assembler = GetIteratorWithFeedbackLazyDeoptContinuationAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"GetIteratorWithFeedbackLazyDeoptContinuation".as_ptr(),
            c"../../src/builtins/builtins-iterator-gen.cc".as_ptr(),
            556,
        );
        CodeStubAssembler::emit_builtin_prolog(
            &raw mut (*assembler).base.base,
            builtin::GetIteratorWithFeedbackLazyDeoptContinuation,
        );
        GetIteratorWithFeedbackLazyDeoptContinuationAssembler::generate_get_iterator_with_feedback_lazy_deopt_continuation_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetIteratorWithFeedbackLazyDeoptContinuationAssembler {
    pub base: IteratorBuiltinsAssembler,
}

impl GetIteratorWithFeedbackLazyDeoptContinuationAssembler {
    pub unsafe fn generate_get_iterator_with_feedback_lazy_deopt_continuation_impl(this: *mut Self) {
        let context = Self::parameter::<Context>(
            this,
            GetIteratorStackParameterDescriptorParameterIndices::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_554_VALUE.p() }),
        );
        let receiver = Self::parameter::<Object>(
            this,
            GetIteratorStackParameterDescriptorParameterIndices::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1818_VALUE.p() }),
        );
        // TODO(v8:10047): Use TaggedIndex here once TurboFan supports it.
        let call_slot_smi = Self::parameter::<Smi>(
            this,
            GetIteratorStackParameterDescriptorParameterIndices::CallSlot,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1017_VALUE.p() }),
        );
        let feedback = Self::parameter::<FeedbackVector>(
            this,
            GetIteratorStackParameterDescriptorParameterIndices::Feedback,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_36_VALUE.p() }),
        );
        let iterator_method = Self::parameter::<Object>(
            this,
            GetIteratorStackParameterDescriptorParameterIndices::Result,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_322_VALUE.p() }),
        );
        // Note, that the builtin also expects the call_slot as a Smi.
        let result = CodeAssembler::call_builtin_t_node_builtin::<Object, Object, Smi, FeedbackVector, Object>(
            &raw mut (*this).base.base.base_code_assembler,
            builtin::CallIteratorWithFeedback,
            TNode::<Object>::from_t_node_context(context),
            receiver,
            iterator_method,
            call_slot_smi,
            feedback,
        );
        CodeAssembler::return_(&raw mut (*this).base.base.base_code_assembler, result);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        IteratorBuiltinsAssembler::destroy(this as *mut IteratorBuiltinsAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        IteratorBuiltinsAssembler::construct(this as *mut IteratorBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: GetIteratorStackParameterDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }
}

impl rt::Destroy for GetIteratorWithFeedbackLazyDeoptContinuationAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut GetIteratorWithFeedbackLazyDeoptContinuationAssembler) {
        GetIteratorWithFeedbackLazyDeoptContinuationAssembler::destroy(this)
    }
}

impl Generate {
    pub unsafe fn CallIteratorWithFeedbackLazyDeoptContinuation(state: *mut CodeAssemblerState) {
        rt::object!(assembler = CallIteratorWithFeedbackLazyDeoptContinuationAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"CallIteratorWithFeedbackLazyDeoptContinuation".as_ptr(),
            c"../../src/builtins/builtins-iterator-gen.cc".as_ptr(),
            572,
        );
        CodeStubAssembler::emit_builtin_prolog(
            &raw mut (*assembler).base.base,
            builtin::CallIteratorWithFeedbackLazyDeoptContinuation,
        );
        CallIteratorWithFeedbackLazyDeoptContinuationAssembler::generate_call_iterator_with_feedback_lazy_deopt_continuation_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallIteratorWithFeedbackLazyDeoptContinuationAssembler {
    pub base: IteratorBuiltinsAssembler,
}

impl CallIteratorWithFeedbackLazyDeoptContinuationAssembler {
    pub unsafe fn generate_call_iterator_with_feedback_lazy_deopt_continuation_impl(this: *mut Self) {
        let context = Self::parameter::<Context>(
            this,
            SingleParameterOnStackDescriptorParameterIndices::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1196_VALUE.p() }),
        );
        let iterator = Self::parameter::<Object>(
            this,
            SingleParameterOnStackDescriptorParameterIndices::Argument,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2010_VALUE.p() }),
        );
        CodeStubAssembler::throw_if_not_js_receiver(
            &raw mut (*this).base.base,
            context,
            iterator,
            MessageTemplate::SymbolIteratorInvalid,
            rt::EMPTY.as_ptr(),
        );
        CodeAssembler::return_(&raw mut (*this).base.base.base_code_assembler, iterator);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        IteratorBuiltinsAssembler::destroy(this as *mut IteratorBuiltinsAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        IteratorBuiltinsAssembler::construct(this as *mut IteratorBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: SingleParameterOnStackDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }
}

impl rt::Destroy for CallIteratorWithFeedbackLazyDeoptContinuationAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallIteratorWithFeedbackLazyDeoptContinuationAssembler) {
        CallIteratorWithFeedbackLazyDeoptContinuationAssembler::destroy(this)
    }
}

impl Generate {
    pub unsafe fn ForOfNextResultDeoptContinuation(state: *mut CodeAssemblerState) {
        rt::object!(assembler = ForOfNextResultDeoptContinuationAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ForOfNextResultDeoptContinuation".as_ptr(),
            c"../../src/builtins/builtins-iterator-gen.cc".as_ptr(),
            581,
        );
        CodeStubAssembler::emit_builtin_prolog(
            &raw mut (*assembler).base.base,
            builtin::ForOfNextResultDeoptContinuation,
        );
        ForOfNextResultDeoptContinuationAssembler::generate_for_of_next_result_deopt_continuation_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForOfNextResultDeoptContinuationAssembler {
    pub base: IteratorBuiltinsAssembler,
}

impl ForOfNextResultDeoptContinuationAssembler {
    pub unsafe fn generate_for_of_next_result_deopt_continuation_impl(this: *mut Self) {
        let context = Self::parameter::<Context>(
            this,
            ForOfNextResultDeoptContinuationDescriptorParameterIndices::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_761_VALUE.p() }),
        );
        let result_object = Self::parameter::<Object>(
            this,
            ForOfNextResultDeoptContinuationDescriptorParameterIndices::ResultObject,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1789_VALUE.p() }),
        );
        rt::object!(
            is_jsreceiver = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_notjsreceiver = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        CodeStubAssembler::branch_if_js_receiver(
            &raw mut (*this).base.base,
            result_object,
            is_jsreceiver,
            if_notjsreceiver,
        );
        bind_2!(this, is_jsreceiver);
        let var_done = TNode::<Object>::from_t_node_js_any(CodeStubAssembler::get_property(
            &raw mut (*this).base.base,
            context,
            <CodeAssemblerCheckedNode<Object, true>>::to_js_any_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base.base_code_assembler,
                result_object,
                rt::EMPTY.as_ptr(),
            )),
            Handle::<Name>::from_handle::<InternalizedString>(FactoryBase::<Factory>::done_string::<Isolate>(
                CodeAssembler::factory(&raw const (*this).base.base.base_code_assembler) as *mut FactoryBase<Factory>,
            )),
        ));
        rt::object!(
            if_done = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_not_done = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeStubAssembler::branch_if_to_boolean_is_true(&raw mut (*this).base.base, var_done, if_done, if_not_done);
        bind_2!(this, if_done);
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_the_hole_read_only(CodeStubAssembler::the_hole_constant(
                &raw mut (*this).base.base,
            )),
        );
        bind_2!(this, if_not_done);
        let value = TNode::<Object>::from_t_node_js_any(CodeStubAssembler::get_property(
            &raw mut (*this).base.base,
            context,
            <CodeAssemblerCheckedNode<Object, true>>::to_js_any_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base.base_code_assembler,
                result_object,
                rt::EMPTY.as_ptr(),
            )),
            Handle::<Name>::from_handle::<InternalizedString>(FactoryBase::<Factory>::value_string(
                CodeAssembler::factory(&raw const (*this).base.base.base_code_assembler) as *mut FactoryBase<Factory>,
            )),
        ));
        CodeAssembler::return_(&raw mut (*this).base.base.base_code_assembler, value);
        bind_2!(this, if_notjsreceiver);
        CodeAssembler::call_runtime_object_function_id_2::<Object>(
            &raw mut (*this).base.base.base_code_assembler,
            FunctionId::ThrowIteratorResultNotAnObject,
            TNode::<Object>::from_t_node_context(context),
            result_object,
        );
        CodeAssembler::unreachable(&raw mut (*this).base.base.base_code_assembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        IteratorBuiltinsAssembler::destroy(this as *mut IteratorBuiltinsAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        IteratorBuiltinsAssembler::construct(this as *mut IteratorBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: ForOfNextResultDeoptContinuationDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }
}

impl rt::Destroy for ForOfNextResultDeoptContinuationAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ForOfNextResultDeoptContinuationAssembler) {
        ForOfNextResultDeoptContinuationAssembler::destroy(this)
    }
}

impl Generate {
    pub unsafe fn ForOfNextLoadDoneLazyDeoptContinuation(state: *mut CodeAssemblerState) {
        rt::object!(assembler = ForOfNextLoadDoneLazyDeoptContinuationAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ForOfNextLoadDoneLazyDeoptContinuation".as_ptr(),
            c"../../src/builtins/builtins-iterator-gen.cc".as_ptr(),
            612,
        );
        CodeStubAssembler::emit_builtin_prolog(
            &raw mut (*assembler).base.base,
            builtin::ForOfNextLoadDoneLazyDeoptContinuation,
        );
        ForOfNextLoadDoneLazyDeoptContinuationAssembler::generate_for_of_next_load_done_lazy_deopt_continuation_impl(
            assembler,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForOfNextLoadDoneLazyDeoptContinuationAssembler {
    pub base: IteratorBuiltinsAssembler,
}

impl ForOfNextLoadDoneLazyDeoptContinuationAssembler {
    pub unsafe fn generate_for_of_next_load_done_lazy_deopt_continuation_impl(this: *mut Self) {
        let context = Self::parameter::<Context>(
            this,
            ForOfNextLoadDoneLazyDeoptContinuationDescriptorParameterIndices::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_67_VALUE.p() }),
        );
        let result_object = Self::parameter::<Object>(
            this,
            ForOfNextLoadDoneLazyDeoptContinuationDescriptorParameterIndices::ResultObject,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_518_VALUE.p() }),
        );
        let done = Self::parameter::<Object>(
            this,
            ForOfNextLoadDoneLazyDeoptContinuationDescriptorParameterIndices::Done,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1966_VALUE.p() }),
        );
        rt::object!(
            if_done = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_not_done = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeStubAssembler::branch_if_to_boolean_is_true(&raw mut (*this).base.base, done, if_done, if_not_done);
        bind_2!(this, if_done);
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_the_hole_read_only(CodeStubAssembler::the_hole_constant(
                &raw mut (*this).base.base,
            )),
        );
        bind_2!(this, if_not_done);
        let value = TNode::<Object>::from_t_node_js_any(CodeStubAssembler::get_property(
            &raw mut (*this).base.base,
            context,
            <CodeAssemblerCheckedNode<Object, true>>::to_js_any_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base.base_code_assembler,
                result_object,
                rt::EMPTY.as_ptr(),
            )),
            Handle::<Name>::from_handle::<InternalizedString>(FactoryBase::<Factory>::value_string(
                CodeAssembler::factory(&raw const (*this).base.base.base_code_assembler) as *mut FactoryBase<Factory>,
            )),
        ));
        CodeAssembler::return_(&raw mut (*this).base.base.base_code_assembler, value);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        IteratorBuiltinsAssembler::destroy(this as *mut IteratorBuiltinsAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        IteratorBuiltinsAssembler::construct(this as *mut IteratorBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: ForOfNextLoadDoneLazyDeoptContinuationDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }
}

impl rt::Destroy for ForOfNextLoadDoneLazyDeoptContinuationAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ForOfNextLoadDoneLazyDeoptContinuationAssembler) {
        ForOfNextLoadDoneLazyDeoptContinuationAssembler::destroy(this)
    }
}

impl Generate {
    pub unsafe fn ForOfNextLoadValueEagerDeoptContinuation(state: *mut CodeAssemblerState) {
        rt::object!(assembler = ForOfNextLoadValueEagerDeoptContinuationAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ForOfNextLoadValueEagerDeoptContinuation".as_ptr(),
            c"../../src/builtins/builtins-iterator-gen.cc".as_ptr(),
            634,
        );
        CodeStubAssembler::emit_builtin_prolog(
            &raw mut (*assembler).base.base,
            builtin::ForOfNextLoadValueEagerDeoptContinuation,
        );
        ForOfNextLoadValueEagerDeoptContinuationAssembler::generate_for_of_next_load_value_eager_deopt_continuation_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForOfNextLoadValueEagerDeoptContinuationAssembler {
    pub base: IteratorBuiltinsAssembler,
}

impl ForOfNextLoadValueEagerDeoptContinuationAssembler {
    pub unsafe fn generate_for_of_next_load_value_eager_deopt_continuation_impl(this: *mut Self) {
        let context = Self::parameter::<Context>(
            this,
            ForOfNextLoadValueEagerDeoptContinuationDescriptorParameterIndices::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1975_VALUE.p() }),
        );
        let result_object = Self::parameter::<Object>(
            this,
            ForOfNextLoadValueEagerDeoptContinuationDescriptorParameterIndices::ResultObject,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_147_VALUE.p() }),
        );
        let value = TNode::<Object>::from_t_node_js_any(CodeStubAssembler::get_property(
            &raw mut (*this).base.base,
            context,
            <CodeAssemblerCheckedNode<Object, true>>::to_js_any_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base.base_code_assembler,
                result_object,
                rt::EMPTY.as_ptr(),
            )),
            Handle::<Name>::from_handle::<InternalizedString>(FactoryBase::<Factory>::value_string(
                CodeAssembler::factory(&raw const (*this).base.base.base_code_assembler) as *mut FactoryBase<Factory>,
            )),
        ));
        CodeAssembler::return_(&raw mut (*this).base.base.base_code_assembler, value);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        IteratorBuiltinsAssembler::destroy(this as *mut IteratorBuiltinsAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        IteratorBuiltinsAssembler::construct(this as *mut IteratorBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: ForOfNextLoadValueEagerDeoptContinuationDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }
}

impl rt::Destroy for ForOfNextLoadValueEagerDeoptContinuationAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ForOfNextLoadValueEagerDeoptContinuationAssembler) {
        ForOfNextLoadValueEagerDeoptContinuationAssembler::destroy(this)
    }
}

impl Generate {
    pub unsafe fn ForOfNextLoadValueLazyDeoptContinuation(state: *mut CodeAssemblerState) {
        rt::object!(assembler = ForOfNextLoadValueLazyDeoptContinuationAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ForOfNextLoadValueLazyDeoptContinuation".as_ptr(),
            c"../../src/builtins/builtins-iterator-gen.cc".as_ptr(),
            644,
        );
        CodeStubAssembler::emit_builtin_prolog(
            &raw mut (*assembler).base.base,
            builtin::ForOfNextLoadValueLazyDeoptContinuation,
        );
        ForOfNextLoadValueLazyDeoptContinuationAssembler::generate_for_of_next_load_value_lazy_deopt_continuation_impl(
            assembler,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForOfNextLoadValueLazyDeoptContinuationAssembler {
    pub base: IteratorBuiltinsAssembler,
}

impl ForOfNextLoadValueLazyDeoptContinuationAssembler {
    pub unsafe fn generate_for_of_next_load_value_lazy_deopt_continuation_impl(this: *mut Self) {
        let value = Self::parameter(
            this,
            ForOfNextLoadValueLazyDeoptContinuationDescriptorParameterIndices::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1655_VALUE.p() }),
        );
        CodeAssembler::return_(&raw mut (*this).base.base.base_code_assembler, value);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        IteratorBuiltinsAssembler::destroy(this as *mut IteratorBuiltinsAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        IteratorBuiltinsAssembler::construct(this as *mut IteratorBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: ForOfNextLoadValueLazyDeoptContinuationDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }
}

impl rt::Destroy for ForOfNextLoadValueLazyDeoptContinuationAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ForOfNextLoadValueLazyDeoptContinuationAssembler) {
        ForOfNextLoadValueLazyDeoptContinuationAssembler::destroy(this)
    }
}

impl Generate {
    /// This builtin creates a FixedArray based on an Iterable and doesn't have a
    /// fast path for anything.
    pub unsafe fn IterableToFixedArrayWithSymbolLookupSlow(state: *mut CodeAssemblerState) {
        // This builtin creates a FixedArray based on an Iterable and doesn't have a
        // fast path for anything.
        rt::object!(assembler = IterableToFixedArrayWithSymbolLookupSlowAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"IterableToFixedArrayWithSymbolLookupSlow".as_ptr(),
            c"../../src/builtins/builtins-iterator-gen.cc".as_ptr(),
            652,
        );
        CodeStubAssembler::emit_builtin_prolog(
            &raw mut (*assembler).base.base,
            builtin::IterableToFixedArrayWithSymbolLookupSlow,
        );
        IterableToFixedArrayWithSymbolLookupSlowAssembler::generate_iterable_to_fixed_array_with_symbol_lookup_slow_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IterableToFixedArrayWithSymbolLookupSlowAssembler {
    pub base: IteratorBuiltinsAssembler,
}

impl IterableToFixedArrayWithSymbolLookupSlowAssembler {
    pub unsafe fn generate_iterable_to_fixed_array_with_symbol_lookup_slow_impl(this: *mut Self) {
        let context = Self::parameter::<Context>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_58::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1740_VALUE.p() }),
        );
        let iterable = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_58::Iterable,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_917_VALUE.p() }),
        );
        let iterator_fn = TNode::<Object>::from_t_node_js_any(IteratorBuiltinsAssembler::get_iterator_method(
            this as *mut IteratorBuiltinsAssembler,
            context,
            iterable,
        ));
        CodeAssembler::tail_call_builtin_builtin::<UnionHeapNumberBigInt, Object>(
            &raw mut (*this).base.base.base_code_assembler,
            builtin::IterableToFixedArray,
            TNode::<Object>::from_t_node_context(context),
            iterable,
            iterator_fn,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        IteratorBuiltinsAssembler::destroy(this as *mut IteratorBuiltinsAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        IteratorBuiltinsAssembler::construct(this as *mut IteratorBuiltinsAssembler, state);
        // This builtin creates a FixedArray based on an Iterable and doesn't have a
        // fast path for anything.
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_58,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        // This builtin creates a FixedArray based on an Iterable and doesn't have a
        // fast path for anything.
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }
}

impl rt::Destroy for IterableToFixedArrayWithSymbolLookupSlowAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut IterableToFixedArrayWithSymbolLookupSlowAssembler) {
        IterableToFixedArrayWithSymbolLookupSlowAssembler::destroy(this)
    }
}
