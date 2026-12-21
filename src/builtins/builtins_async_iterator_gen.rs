// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-async-iterator-gen.cc

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::gen_::torque_generated::csa_types::TorqueStructIteratorRecord;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::functional::{function_2, function_3, function_37};
use crate::lib::optional::{NULLOPT, optional_3};
use crate::lib::source_location::source_location;
use crate::lib::tuple::tie_with_2_args;
use crate::lib::utility::{make_pair, pair};
use crate::src::builtins::builtins::Generate;
use crate::src::builtins::builtins_async_gen::AsyncBuiltinsAssembler;
use crate::src::builtins::builtins_descriptors::{
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_41,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_72,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_73,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_74,
};
use crate::src::builtins::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_124_VALUE, SOURCE_LOCATION_IMPL_1422_VALUE, SOURCE_LOCATION_IMPL_1551_VALUE,
    SOURCE_LOCATION_IMPL_1579_VALUE, SOURCE_LOCATION_IMPL_1956_VALUE, SOURCE_LOCATION_IMPL_643_VALUE,
    SOURCE_LOCATION_IMPL_817_VALUE, SOURCE_LOCATION_IMPL_959_VALUE,
};
use crate::src::codegen::code_stub_assembler::CodeStubArguments;
use crate::src::codegen::tnode::{
    Int32T, MachineTypeOf_2, PHI_MACHINE_REPRESENTATION_OF_JS_ANY, PHI_MACHINE_REPRESENTATION_OF_OBJECT, TNode,
};
use crate::src::common::globals::{BranchHint, GotoHint, int31_t};
use crate::src::common::message_template::MessageTemplate;
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerCheckedNode, CodeAssemblerLabel, CodeAssemblerLabelType, CodeAssemblerState,
    ScopedExceptionHandler, TypedCodeAssemblerVariable, cast, cast_2,
};
use crate::src::handles::handles::Handle_2;
use crate::src::objects::contexts::{Context, ContextField, NativeContext};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSAsyncFromSyncIterator, JSIteratorResult, JSObject, JSReceiver};
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::{Boolean, True, Undefined};
use crate::src::objects::string::String;
use crate::src::objects::tagged::ReadOnly;
use crate::src::objects::union::JSAny;
use crate::src::roots::roots::RootIndex;
use crate::src::runtime::runtime::FunctionId;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncFromSyncBuiltinsAssembler {
    pub base: AsyncBuiltinsAssembler,
}

rt::derives!(AsyncFromSyncBuiltinsAssembler, base: AsyncBuiltinsAssembler);

impl AsyncFromSyncBuiltinsAssembler {
    #[inline]
    pub unsafe fn destroy(&self) { AsyncBuiltinsAssembler::destroy(self); }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CloseOnRejectionOption {
    DoNotCloseOnRejection,
    CloseOnRejection,
}

/// Synthetic Context for the AsyncFromSyncIterator rejection closure that
/// closes the underlying sync iterator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncFromSyncIteratorCloseSyncAndRethrowContext {
    pub _empty: u8,
}

pub type AsyncFromSyncIteratorCloseSyncAndRethrowContextFields = u32;
impl AsyncFromSyncIteratorCloseSyncAndRethrowContext {
    pub const SYNC_ITERATOR: AsyncFromSyncIteratorCloseSyncAndRethrowContextFields =
        ContextField::MIN_CONTEXT_SLOTS as u32;
    pub const LENGTH: AsyncFromSyncIteratorCloseSyncAndRethrowContextFields = Self::SYNC_ITERATOR + 1;
}

impl AsyncFromSyncBuiltinsAssembler {
    /// The 'next' and 'return' take an optional value parameter, and the 'throw'
    /// method take an optional reason parameter.
    pub const VALUE_OR_REASON_ARG: i32 = 0;

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { AsyncBuiltinsAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn generate_async_from_sync_iterator_method(
        &self,
        args: Ptr<CodeStubArguments>,
        context: TNode<Context>,
        iterator: TNode<Object>,
        sent_value: TNode<Object>,
        name: Handle_2<String>,
        if_method_undefined: Ptr<function_37>,
        operation_name: Ptr<i8>,
        close_on_rejection: CloseOnRejectionOption,
        reject_label_type: CodeAssemblerLabelType,
        initial_exception_value: optional_3<TNode<Object>>,
    ) {
        let get_method =
            AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure { this_: self.p(), context, name };
        rt::object!(
            function_2<*mut TNode<JSReceiver>, TNode<Object>>,
            t = function_2::<*mut TNode<JSReceiver>, TNode<Object>>::construct_2::<
                AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure,
            >(get_method)
        );
        self.generate_async_from_sync_iterator_method_fn(
            args,
            context,
            iterator,
            sent_value,
            t,
            if_method_undefined,
            operation_name,
            close_on_rejection,
            reject_label_type,
            initial_exception_value,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure {
    pub this_: Ptr<AsyncFromSyncBuiltinsAssembler>,
    pub context: TNode<Context>,
    pub name: Handle_2<String>,
}

impl AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure {
    #[inline]
    pub unsafe fn call(&self, sync_iterator: TNode<JSReceiver>) -> TNode<JSAny> {
        self.this_.get_property(
            self.context,
            TNode::from_t_node_js_receiver(sync_iterator),
            Handle_2::from_handle(self.name),
        )
    }
}

impl AsyncFromSyncBuiltinsAssembler {
    /// This implements common steps found in various AsyncFromSyncIterator prototype
    /// methods followed by
    /// https://tc39.es/ecma262/#sec-asyncfromsynciteratorcontinuation. The
    /// differences between the various prototype methods are handled by the
    /// get_method and if_method_undefined callbacks.
    pub unsafe fn generate_async_from_sync_iterator_method_fn(
        &self,
        args: Ptr<CodeStubArguments>,
        context: TNode<Context>,
        iterator: TNode<Object>,
        sent_value: TNode<Object>,
        get_method: Ptr<function_2<*mut TNode<JSReceiver>, TNode<Object>>>,
        if_method_undefined: Ptr<function_37>,
        operation_name: Ptr<i8>,
        close_on_rejection: CloseOnRejectionOption,
        reject_label_type: CodeAssemblerLabelType,
        initial_exception_value: optional_3<TNode<Object>>,
    ) {
        let native_context = self.load_native_context(context);
        let promise = self.base_torque_generated_exported_macros_assembler.NewJSPromise_2(context);
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_exception = TypedCodeAssemblerVariable::<Object>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(
                if initial_exception_value.to_bool() {
                    *initial_exception_value.deref_mut_2()
                } else {
                    TNode::<Object>::from_t_node_undefined_read_only(self.undefined_constant())
                },
                self.base_code_assembler.p()
            )
        );
        rt::object!(
            maybe_close_sync_then_reject_promise =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), reject_label_type)
        );
        rt::object!(
            maybe_close_sync_if_not_done_then_reject_promise =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), reject_label_type)
        );
        // At this time %AsyncFromSyncIterator% does not escape to user code, and so
        // cannot be called with an incompatible receiver.
        self.fast_check(self.has_instance_type(
            cast!(self, iterator, Object, HeapObject),
            instance_types::JS_ASYNC_FROM_SYNC_ITERATOR_TYPE,
        ));
        let async_iterator = cast!(self, iterator, Object, JSAsyncFromSyncIterator);
        let sync_iterator = self.load_object_field_as::<JSReceiver, MachineTypeOf_2<JSReceiver>>(
            TNode::<HeapObject>::from_t_node_js_async_from_sync_iterator(async_iterator),
            offset_of!(JSAsyncFromSyncIterator, sync_iterator) as i32,
        );
        let method = get_method.call(sync_iterator);
        if if_method_undefined.to_bool() {
            rt::object!(
                if_isnotundefined =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            self.goto_if_not(TNode::from_t_node(self.is_null_or_undefined(method)), if_isnotundefined, GotoHint::None);
            if_method_undefined.call_fn(native_context, promise, sync_iterator, maybe_close_sync_then_reject_promise);
            self.bind(if_isnotundefined);
        }
        rt::object!(
            TypedCodeAssemblerVariable<JSAny>,
            iter_result = TypedCodeAssemblerVariable::<JSAny>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_JS_ANY as u8 },
            >(self.base_code_assembler.p())
        );
        {
            rt::object!(
                has_sent_value =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                no_sent_value =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                merge =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                handler = ScopedExceptionHandler::construct_code_assembler_label(
                    self.base_code_assembler.p(),
                    maybe_close_sync_then_reject_promise,
                    var_exception
                )
            );
            self.branch_integral_t(
                TNode::from_t_node(self.int_ptr_greater_than(
                    TNode::from_t_node_int_ptr_t(args.get_length_without_receiver()),
                    TNode::from_t_node_int_ptr_t(self.int_ptr_constant(Self::VALUE_OR_REASON_ARG as isize)),
                )),
                has_sent_value,
                no_sent_value,
                BranchHint::None,
            );
            self.bind(has_sent_value);
            iter_result.assign(self.call::<Object>(context, method, sync_iterator, sent_value));
            self.goto(merge);
            self.bind(no_sent_value);
            iter_result.assign(self.call_object(context, method, sync_iterator));
            self.goto(merge);
            self.bind(merge);
        }
        let mut value = TNode::<Object>::new();
        let mut done = TNode::<Boolean>::new();
        let mut t = self.load_iterator_result(
            context,
            native_context,
            iter_result.value(),
            maybe_close_sync_then_reject_promise,
            var_exception,
        );
        Ptr::to(&mut tie_with_2_args(value.p(), done.p())).assign_pair(t.p());
        let promise_fun = cast!(
            self,
            self.base_torque_generated_exported_macros_assembler.LoadContextElementNoCell_3(
                TNode::from_t_node_native_context(native_context),
                ContextField::PROMISE_FUNCTION_INDEX as i32
            ),
            Object,
            JSFunction
        );
        // 6. Let valueWrapper be PromiseResolve(%Promise%, « value »).
        //    IfAbruptRejectPromise(valueWrapper, promiseCapability).
        let value_wrapper: TNode<Object> = {
            rt::object!(
                handler = ScopedExceptionHandler::construct_code_assembler_label(
                    self.base_code_assembler.p(),
                    maybe_close_sync_if_not_done_then_reject_promise,
                    var_exception
                )
            );
            self.call_builtin_with_2_args::<Object, JSFunction, Object>(
                builtin::PromiseResolve,
                TNode::from_t_node_native_context(native_context),
                promise_fun,
                value,
            )
        };
        // 10. Let onFulfilled be CreateBuiltinFunction(unwrap, 1, "", « »).
        let on_fulfilled = self.create_unwrap_closure(native_context, done);
        // 12. If done is true, or if closeOnRejection is false, then
        //   a. Let onRejected be undefined.
        // 13. Else,
        //   [...]
        //   b. Let onRejected be CreateBuiltinFunction(closeIterator, 1, "", « »).
        let on_rejected: TNode<Object> = if matches!(close_on_rejection, CloseOnRejectionOption::CloseOnRejection) {
            let a = self.is_true(
                TNode::from_t_node_boolean(done),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1551_VALUE.p() }),
            );
            rt::object!(
                function_3<TNode<Object>>,
                t_2 = function_3::<TNode<Object>>::construct::<
                    AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure_3,
                >(AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure_3 {
                    this_: self.p()
                })
            );
            rt::object!(
                function_3<TNode<Object>>,
                t_3 = function_3::<TNode<Object>>::construct::<
                    AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure_2,
                >(AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure_2 {
                    this_: self.p(),
                    native_context,
                    sync_iterator
                })
            );
            self.select::<Object, { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 }>(a, t_2, t_3, BranchHint::None)
        } else {
            TNode::<Object>::from_t_node_undefined_read_only(self.undefined_constant())
        };
        // 14. Perform ! PerformPromiseThen(valueWrapper,
        //     onFulfilled, onRejected, promiseCapability).
        args.pop_and_return(self.call_builtin_with_4_args::<JSAny, Object, JSFunction, Object, JSPromise>(
            builtin::PerformPromiseThen,
            TNode::from_t_node_context(context),
            value_wrapper,
            on_fulfilled,
            on_rejected,
            promise,
        ));
        rt::object!(
            reject_promise =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.bind(maybe_close_sync_if_not_done_then_reject_promise);
        if matches!(close_on_rejection, CloseOnRejectionOption::CloseOnRejection) {
            self.goto_if(
                TNode::from_t_node(self.is_false(
                    TNode::from_t_node_boolean(done),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_124_VALUE.p() }),
                )),
                maybe_close_sync_then_reject_promise,
                GotoHint::None,
            );
        }
        self.goto(reject_promise);
        self.bind(maybe_close_sync_then_reject_promise);
        if matches!(close_on_rejection, CloseOnRejectionOption::CloseOnRejection) {
            // 7. If valueWrapper is an abrupt completion, done is false, and
            //    closeOnRejection is true, then
            //   a. Set valueWrapper to Completion(IteratorClose(syncIteratorRecord,
            //      valueWrapper)).
            let sync_iterator_record = TorqueStructIteratorRecord { object: sync_iterator, next: TNode::new() };
            self.base_torque_generated_exported_macros_assembler
                .IteratorCloseOnException(context, sync_iterator_record.object);
        }
        self.goto(reject_promise);
        self.bind(reject_promise);
        let exception = var_exception.value();
        self.call_builtin_with_3_args::<Object, JSPromise, Object, ReadOnly<True>>(
            builtin::RejectPromise,
            TNode::from_t_node_context(context),
            promise,
            exception,
            self.true_constant(),
        );
        args.pop_and_return(TNode::from_t_node_js_promise(promise));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure_3 {
    pub this_: Ptr<AsyncFromSyncBuiltinsAssembler>,
}

impl AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure_3 {
    #[inline]
    pub unsafe fn call(&self) -> TNode<ReadOnly<Undefined>> { self.this_.undefined_constant() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure_2 {
    pub this_: Ptr<AsyncFromSyncBuiltinsAssembler>,
    pub native_context: TNode<NativeContext>,
    pub sync_iterator: TNode<JSReceiver>,
}

impl AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure_2 {
    #[inline]
    pub unsafe fn call(&self) -> TNode<JSFunction> {
        self.this_
            .create_async_from_sync_iterator_close_sync_and_rethrow_closure(self.native_context, self.sync_iterator)
    }
}

impl AsyncFromSyncBuiltinsAssembler {
    /// Load "value" and "done" from an iterator result object. If an exception
    /// is thrown at any point, jumps to the `if_exception` label with exception
    /// stored in `var_exception`.
    ///
    /// Returns a Pair of Nodes, whose first element is the value of the "value"
    /// property, and whose second element is the value of the "done" property,
    /// converted to a Boolean if needed.
    pub unsafe fn load_iterator_result(
        &self,
        context: TNode<Context>,
        native_context: TNode<NativeContext>,
        iter_result: TNode<JSAny>,
        if_exception: Ptr<CodeAssemblerLabel>,
        var_exception: Ptr<TypedCodeAssemblerVariable<Object>>,
    ) -> pair<TNode<Object>, TNode<Boolean>> {
        rt::object!(
            if_fastpath =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_slowpath =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            merge = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            to_boolean =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            done = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_notanobject =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        self.goto_if(
            TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_js_any(iter_result))),
            if_notanobject,
            GotoHint::None,
        );
        let iter_result_map = self.load_map(cast!(self, iter_result, JSAny, HeapObject));
        self.goto_if_not(
            TNode::from_t_node(self.js_any_is_not_primitive_map(iter_result_map)),
            if_notanobject,
            GotoHint::None,
        );
        let fast_iter_result_map = self.base_torque_generated_exported_macros_assembler.LoadContextElementNoCell_3(
            TNode::from_t_node_native_context(native_context),
            ContextField::ITERATOR_RESULT_MAP_INDEX as i32,
        );
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_value = TypedCodeAssemblerVariable::<Object>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 }>(
                self.base_code_assembler.p()
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_done = TypedCodeAssemblerVariable::<Object>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 }>(
                self.base_code_assembler.p()
            )
        );
        self.branch_integral_t(
            TNode::from_t_node(self.tagged_equal(
                TNode::from_t_node_map(iter_result_map),
                TNode::from_t_node_object(fast_iter_result_map),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_959_VALUE.p() }),
            )),
            if_fastpath,
            if_slowpath,
            BranchHint::None,
        );
        self.bind(if_fastpath);
        let fast_iter_result = cast!(self, iter_result, JSAny, JSObject);
        var_done.assign(
            self.load_object_field(
                TNode::from_t_node_js_object(fast_iter_result),
                JSIteratorResult::DONE_OFFSET as i32,
            ),
        );
        var_value.assign(
            self.load_object_field(
                TNode::from_t_node_js_object(fast_iter_result),
                JSIteratorResult::VALUE_OFFSET as i32,
            ),
        );
        self.goto(merge);
        self.bind(if_slowpath);
        {
            rt::object!(
                handler = ScopedExceptionHandler::construct_code_assembler_label(
                    self.base_code_assembler.p(),
                    if_exception,
                    var_exception
                )
            );
            // Let nextDone be iterator_complete(nextResult).
            // IfAbruptRejectPromise(nextDone, promiseCapability).
            let iter_result_done = TNode::<Object>::from_t_node_js_any(self.get_property(
                context,
                iter_result,
                Handle_2::from_handle(self.factory().done_string()),
            ));
            // Let nextValue be IteratorValue(nextResult).
            // IfAbruptRejectPromise(nextValue, promiseCapability).
            let iter_result_value = TNode::<Object>::from_t_node_js_any(self.get_property(
                context,
                iter_result,
                Handle_2::from_handle(self.factory().value_string()),
            ));
            var_value.assign(iter_result_value);
            var_done.assign(iter_result_done);
            self.goto(merge);
        }
        self.bind(if_notanobject);
        // Sync iterator result is not an object --- Produce a type_error and jump
        // to the `if_exception` path.
        let error = TNode::<Object>::from_t_node_heap_object(self.make_type_error_js_any(
            MessageTemplate::IteratorResultNotAnObject,
            context,
            iter_result,
        ));
        var_exception.assign(error);
        self.goto(if_exception);
        self.bind(merge);
        // Ensure `iterResult.done` is a Boolean.
        self.goto_if(
            TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(var_done.value()))),
            to_boolean,
            GotoHint::None,
        );
        self.branch_integral_t(
            TNode::from_t_node(self.is_boolean(cast!(self, var_done.value(), Object, HeapObject))),
            done,
            to_boolean,
            BranchHint::None,
        );
        self.bind(to_boolean);
        let result = self.call_builtin_with_arg::<Object, Object>(
            builtin::ToBoolean,
            TNode::from_t_node_context(context),
            var_done.value(),
        );
        var_done.assign(result);
        self.goto(done);
        self.bind(done);
        pair::<TNode<Object>, TNode<Boolean>>::from_pair(Ptr::to(&mut make_pair::<
            TNode<Object>,
            CodeAssemblerCheckedNode<Object, true>,
            _,
            _,
            TNode<Object>,
            CodeAssemblerCheckedNode<Object, true>,
        >(
            var_value.value(),
            self.cast_t_node::<Object>(var_done.value(), Ptr::new(rt::EMPTY.as_ptr())),
        )))
    }

    pub unsafe fn create_async_from_sync_iterator_close_sync_and_rethrow_closure(
        &self,
        native_context: TNode<NativeContext>,
        sync_iterator: TNode<JSReceiver>,
    ) -> TNode<JSFunction> {
        let closure_context =
            self.allocate_async_from_sync_iterator_close_sync_and_rethrow_context(native_context, sync_iterator);
        self.allocate_root_function_with_context_root_index(
            RootIndex::AsyncFromSyncIteratorCloseSyncAndRethrowSharedFun,
            closure_context,
            optional_3::from_value_2(native_context),
        )
    }

    pub unsafe fn allocate_async_from_sync_iterator_close_sync_and_rethrow_context(
        &self,
        native_context: TNode<NativeContext>,
        sync_iterator: TNode<JSReceiver>,
    ) -> TNode<Context> {
        let context = self.base_torque_generated_exported_macros_assembler.AllocateSyntheticFunctionContext(
            native_context,
            int31_t::new(AsyncFromSyncIteratorCloseSyncAndRethrowContext::LENGTH as i32),
        );
        self.store_context_element_no_write_barrier(
            context,
            AsyncFromSyncIteratorCloseSyncAndRethrowContext::SYNC_ITERATOR as i32,
            TNode::from_t_node_js_receiver(sync_iterator),
        );
        context
    }
}

/// https://tc39.es/ecma262/#sec-%asyncfromsynciteratorprototype%.next
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncFromSyncIteratorPrototypeNextAssembler {
    pub base: AsyncFromSyncBuiltinsAssembler,
}

rt::derives!(AsyncFromSyncIteratorPrototypeNextAssembler, base: AsyncFromSyncBuiltinsAssembler);

impl AsyncFromSyncIteratorPrototypeNextAssembler {
    pub unsafe fn generate_async_from_sync_iterator_prototype_next_impl(&self) {
        let argc =
            self.change_int32_to_int_ptr(TNode::from_t_node_int32_t(self.unchecked_parameter(
                BuiltinArrayIncludesInterfaceDescriptorParameterIndices_72::JSActualArgumentsCount,
            )));
        rt::local!(args = CodeStubArguments::construct(self.base.base.base.base.p(), argc));
        let iterator = TNode::<Object>::from_t_node_js_any(args.get_receiver());
        let value = TNode::<Object>::from_t_node_js_any(
            args.get_optional_argument_value_i32(AsyncFromSyncBuiltinsAssembler::VALUE_OR_REASON_ARG),
        );
        let context = self.parameter(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_72::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1956_VALUE.p() }),
        );
        let get_method = GenerateAsyncFromSyncIteratorPrototypeNextImplClosure { this_: self.p(), iterator };
        rt::object!(
            function_2<*mut TNode<JSReceiver>, TNode<Object>>,
            t = function_2::<*mut TNode<JSReceiver>, TNode<Object>>::construct_2::<
                GenerateAsyncFromSyncIteratorPrototypeNextImplClosure,
            >(get_method)
        );
        rt::scoped!(function_37, t_2 = function_37::new());
        self.generate_async_from_sync_iterator_method_fn(
            args,
            context,
            iterator,
            value,
            t,
            t_2.p(),
            c"[Async-from-Sync Iterator].prototype.next".p(),
            CloseOnRejectionOption::CloseOnRejection,
            CodeAssemblerLabelType::Deferred,
            optional_3::from_nullopt_t(NULLOPT),
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { AsyncFromSyncBuiltinsAssembler::destroy(self); }
}

impl Generate {
    pub unsafe fn AsyncFromSyncIteratorPrototypeNext(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // https://tc39.es/ecma262/#sec-%asyncfromsynciteratorprototype%.next
        rt::object!(assembler = AsyncFromSyncIteratorPrototypeNextAssembler::construct(state));
        state.set_initial_debug_information(
            c"AsyncFromSyncIteratorPrototypeNext".p(),
            c"../../src/builtins/builtins-async-iterator-gen.cc".p(),
            325,
        );
        assembler.emit_builtin_prolog(builtin::AsyncFromSyncIteratorPrototypeNext);
        assembler.generate_async_from_sync_iterator_prototype_next_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateAsyncFromSyncIteratorPrototypeNextImplClosure {
    pub this_: Ptr<AsyncFromSyncIteratorPrototypeNextAssembler>,
    pub iterator: TNode<Object>,
}

impl GenerateAsyncFromSyncIteratorPrototypeNextImplClosure {
    #[inline]
    pub unsafe fn call(&self, unused: TNode<JSReceiver>) -> TNode<Object> {
        self.this_.load_object_field(
            cast_2!(self, self.iterator, Object, HeapObject),
            offset_of!(JSAsyncFromSyncIterator, next) as i32,
        )
    }
}

impl AsyncFromSyncIteratorPrototypeNextAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        AsyncFromSyncBuiltinsAssembler::construct(self, state);
        // https://tc39.es/ecma262/#sec-%asyncfromsynciteratorprototype%.next
    }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_72,
        loc: SourceLocation,
    ) -> TNode<Context> {
        // https://tc39.es/ecma262/#sec-%asyncfromsynciteratorprototype%.next
        CodeAssembler::parameter::<Context>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_72,
    ) -> TNode<Int32T> {
        // https://tc39.es/ecma262/#sec-%asyncfromsynciteratorprototype%.next
        CodeAssembler::unchecked_parameter::<Int32T>(self, index as i32)
    }
}

impl rt::Destroy for AsyncFromSyncIteratorPrototypeNextAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AsyncFromSyncIteratorPrototypeNextAssembler) {
        AsyncFromSyncIteratorPrototypeNextAssembler::destroy(&*this)
    }
}

/// https://tc39.es/ecma262/#sec-%asyncfromsynciteratorprototype%.return
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncFromSyncIteratorPrototypeReturnAssembler {
    pub base: AsyncFromSyncBuiltinsAssembler,
}

rt::derives!(AsyncFromSyncIteratorPrototypeReturnAssembler, base: AsyncFromSyncBuiltinsAssembler);

impl AsyncFromSyncIteratorPrototypeReturnAssembler {
    pub unsafe fn generate_async_from_sync_iterator_prototype_return_impl(&self) {
        let argc =
            self.change_int32_to_int_ptr(TNode::from_t_node_int32_t(self.unchecked_parameter(
                BuiltinArrayIncludesInterfaceDescriptorParameterIndices_73::JSActualArgumentsCount,
            )));
        rt::local!(args = CodeStubArguments::construct(self.base.base.base.base.p(), argc));
        let iterator = TNode::<Object>::from_t_node_js_any(args.get_receiver());
        let value = TNode::<Object>::from_t_node_js_any(
            args.get_optional_argument_value_i32(AsyncFromSyncBuiltinsAssembler::VALUE_OR_REASON_ARG),
        );
        let context = self.parameter(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_73::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_817_VALUE.p() }),
        );
        let if_return_undefined =
            GenerateAsyncFromSyncIteratorPrototypeReturnImplClosure { this_: self.p(), args, context, value };
        let a = Handle_2::<String>::from_handle(self.factory().return_string());
        rt::object!(
            function_37,
            t = function_37::construct::<GenerateAsyncFromSyncIteratorPrototypeReturnImplClosure>(if_return_undefined)
        );
        self.generate_async_from_sync_iterator_method(
            args,
            context,
            iterator,
            value,
            a,
            t,
            c"[Async-from-Sync Iterator].prototype.return".p(),
            CloseOnRejectionOption::DoNotCloseOnRejection,
            CodeAssemblerLabelType::Deferred,
            optional_3::from_nullopt_t(NULLOPT),
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { AsyncFromSyncBuiltinsAssembler::destroy(self); }
}

impl Generate {
    pub unsafe fn AsyncFromSyncIteratorPrototypeReturn(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // https://tc39.es/ecma262/#sec-%asyncfromsynciteratorprototype%.return
        rt::object!(assembler = AsyncFromSyncIteratorPrototypeReturnAssembler::construct(state));
        state.set_initial_debug_information(
            c"AsyncFromSyncIteratorPrototypeReturn".p(),
            c"../../src/builtins/builtins-async-iterator-gen.cc".p(),
            345,
        );
        assembler.emit_builtin_prolog(builtin::AsyncFromSyncIteratorPrototypeReturn);
        assembler.generate_async_from_sync_iterator_prototype_return_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateAsyncFromSyncIteratorPrototypeReturnImplClosure {
    pub this_: Ptr<AsyncFromSyncIteratorPrototypeReturnAssembler>,
    pub args: Ptr<CodeStubArguments>,
    pub context: TNode<Context>,
    pub value: TNode<Object>,
}

impl GenerateAsyncFromSyncIteratorPrototypeReturnImplClosure {
    #[inline]
    pub unsafe fn call(
        &self,
        native_context: TNode<NativeContext>,
        promise: TNode<JSPromise>,
        sync_iterator: TNode<JSReceiver>,
        if_exception: Ptr<CodeAssemblerLabel>,
    ) {
        // If return is undefined, then
        // Let iterResult be ! CreateIterResultObject(value, true)
        let iter_result = self.this_.call_builtin_with_2_args::<Object, Object, ReadOnly<True>>(
            builtin::CreateIterResultObject,
            TNode::from_t_node_context(self.context),
            self.value,
            self.this_.true_constant(),
        );
        // Perform ! Call(promiseCapability.[[Resolve]], undefined, « iterResult »).
        // IfAbruptRejectPromise(nextDone, promiseCapability).
        // Return promiseCapability.[[Promise]].
        self.this_.call_builtin_with_2_args::<Object, JSPromise, Object>(
            builtin::ResolvePromise,
            TNode::from_t_node_context(self.context),
            promise,
            iter_result,
        );
        self.args.pop_and_return(TNode::from_t_node_js_promise(promise));
    }
}

impl AsyncFromSyncIteratorPrototypeReturnAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        AsyncFromSyncBuiltinsAssembler::construct(self, state);
        // https://tc39.es/ecma262/#sec-%asyncfromsynciteratorprototype%.return
    }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_73,
        loc: SourceLocation,
    ) -> TNode<Context> {
        // https://tc39.es/ecma262/#sec-%asyncfromsynciteratorprototype%.return
        CodeAssembler::parameter::<Context>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_73,
    ) -> TNode<Int32T> {
        // https://tc39.es/ecma262/#sec-%asyncfromsynciteratorprototype%.return
        CodeAssembler::unchecked_parameter::<Int32T>(self, index as i32)
    }
}

impl rt::Destroy for AsyncFromSyncIteratorPrototypeReturnAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AsyncFromSyncIteratorPrototypeReturnAssembler) {
        AsyncFromSyncIteratorPrototypeReturnAssembler::destroy(&*this)
    }
}

/// https://tc39.es/ecma262/#sec-%asyncfromsynciteratorprototype%.throw
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncFromSyncIteratorPrototypeThrowAssembler {
    pub base: AsyncFromSyncBuiltinsAssembler,
}

rt::derives!(AsyncFromSyncIteratorPrototypeThrowAssembler, base: AsyncFromSyncBuiltinsAssembler);

impl AsyncFromSyncIteratorPrototypeThrowAssembler {
    pub unsafe fn generate_async_from_sync_iterator_prototype_throw_impl(&self) {
        let argc =
            self.change_int32_to_int_ptr(TNode::from_t_node_int32_t(self.unchecked_parameter(
                BuiltinArrayIncludesInterfaceDescriptorParameterIndices_74::JSActualArgumentsCount,
            )));
        rt::local!(args = CodeStubArguments::construct(self.base.base.base.base.p(), argc));
        let iterator = TNode::<Object>::from_t_node_js_any(args.get_receiver());
        let reason = TNode::<Object>::from_t_node_js_any(
            args.get_optional_argument_value_i32(AsyncFromSyncBuiltinsAssembler::VALUE_OR_REASON_ARG),
        );
        let context = self.parameter(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_74::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_643_VALUE.p() }),
        );
        // 8. If throw is undefined, then
        let if_throw_undefined =
            GenerateAsyncFromSyncIteratorPrototypeThrowImplClosure { this_: self.p(), args, context };
        let a = Handle_2::<String>::from_handle(self.factory().throw_string());
        rt::object!(
            function_37,
            t = function_37::construct::<GenerateAsyncFromSyncIteratorPrototypeThrowImplClosure>(if_throw_undefined)
        );
        self.generate_async_from_sync_iterator_method(
            args,
            context,
            iterator,
            reason,
            a,
            t,
            c"[Async-from-Sync Iterator].prototype.throw".p(),
            CloseOnRejectionOption::CloseOnRejection,
            CodeAssemblerLabelType::NonDeferred,
            optional_3::from_value_2(reason),
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { AsyncFromSyncBuiltinsAssembler::destroy(self); }
}

impl Generate {
    pub unsafe fn AsyncFromSyncIteratorPrototypeThrow(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // https://tc39.es/ecma262/#sec-%asyncfromsynciteratorprototype%.throw
        rt::object!(assembler = AsyncFromSyncIteratorPrototypeThrowAssembler::construct(state));
        state.set_initial_debug_information(
            c"AsyncFromSyncIteratorPrototypeThrow".p(),
            c"../../src/builtins/builtins-async-iterator-gen.cc".p(),
            379,
        );
        assembler.emit_builtin_prolog(builtin::AsyncFromSyncIteratorPrototypeThrow);
        assembler.generate_async_from_sync_iterator_prototype_throw_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateAsyncFromSyncIteratorPrototypeThrowImplClosure {
    pub this_: Ptr<AsyncFromSyncIteratorPrototypeThrowAssembler>,
    pub args: Ptr<CodeStubArguments>,
    pub context: TNode<Context>,
}

impl GenerateAsyncFromSyncIteratorPrototypeThrowImplClosure {
    #[inline]
    pub unsafe fn call(
        &self,
        native_context: TNode<NativeContext>,
        promise: TNode<JSPromise>,
        sync_iterator: TNode<JSReceiver>,
        if_exception: Ptr<CodeAssemblerLabel>,
    ) {
        // a. NOTE: If syncIterator does not have a `throw` method, close it to
        //    give it a chance to clean up before we reject the capability.
        // b. Let closeCompletion be NormalCompletion(~empty~).
        // c. Let result be Completion(IteratorClose(syncIteratorRecord,
        //    closeCompletion)).
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_reject_value = TypedCodeAssemblerVariable::<Object>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(self.this_.base_code_assembler.p())
        );
        rt::object!(
            done =
                CodeAssemblerLabel::construct(self.this_.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        {
            rt::object!(
                handler = ScopedExceptionHandler::construct_code_assembler_label(
                    self.this_.base_code_assembler.p(),
                    done,
                    var_reject_value
                )
            );
            let sync_iterator_record = TorqueStructIteratorRecord { object: sync_iterator, next: TNode::new() };
            self.this_
                .base_torque_generated_exported_macros_assembler
                .IteratorClose(self.context, sync_iterator_record);
            // d. IfAbruptRejectPromise(result, promiseCapability).
            // (Done below)
        }
        // e. NOTE: The next step throws a *TypeError* to indicate that there
        //    was a protocol violation: syncIterator does not have a `throw`
        //    method.
        // f. NOTE: If closing syncIterator does not throw then the result of
        //    that operation is ignored, even if it yields a rejected promise.
        // g. Perform ! Call(promiseCapability.[[Reject]], *undefined*, « a
        //    newly created *type_error* object »).
        var_reject_value.assign(TNode::<Object>::from_t_node_heap_object(
            self.this_.make_type_error_message_template(MessageTemplate::ThrowMethodMissing, self.context),
        ));
        self.this_.goto(done);
        self.this_.bind(done);
        self.this_.call_builtin_with_3_args::<Object, JSPromise, Object, ReadOnly<True>>(
            builtin::RejectPromise,
            TNode::from_t_node_context(self.context),
            promise,
            var_reject_value.value(),
            self.this_.true_constant(),
        );
        self.args.pop_and_return(TNode::from_t_node_js_promise(promise));
    }
}

impl AsyncFromSyncIteratorPrototypeThrowAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        AsyncFromSyncBuiltinsAssembler::construct(self, state);
        // https://tc39.es/ecma262/#sec-%asyncfromsynciteratorprototype%.throw
    }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_74,
        loc: SourceLocation,
    ) -> TNode<Context> {
        // https://tc39.es/ecma262/#sec-%asyncfromsynciteratorprototype%.throw
        CodeAssembler::parameter::<Context>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_74,
    ) -> TNode<Int32T> {
        // https://tc39.es/ecma262/#sec-%asyncfromsynciteratorprototype%.throw
        CodeAssembler::unchecked_parameter::<Int32T>(self, index as i32)
    }
}

impl rt::Destroy for AsyncFromSyncIteratorPrototypeThrowAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AsyncFromSyncIteratorPrototypeThrowAssembler) {
        AsyncFromSyncIteratorPrototypeThrowAssembler::destroy(&*this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncFromSyncIteratorCloseSyncAndRethrowAssembler {
    pub base: AsyncFromSyncBuiltinsAssembler,
}

rt::derives!(AsyncFromSyncIteratorCloseSyncAndRethrowAssembler, base: AsyncFromSyncBuiltinsAssembler);

impl AsyncFromSyncIteratorCloseSyncAndRethrowAssembler {
    pub unsafe fn generate_async_from_sync_iterator_close_sync_and_rethrow_impl(&self) {
        // https://tc39.es/ecma262/#sec-asyncfromsynciteratorcontinuation
        //
        // 13. [...]
        //   a. Let closeIterator be a new Abstract Closure with parameters (error)
        //      that captures syncIteratorRecord and performs the following steps
        //      when called:
        //        i. Return ? IteratorClose(syncIteratorRecord,
        //           ThrowCompletion(error)).

        let error = self.parameter::<Object>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_41::Error,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1422_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_41::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1579_VALUE.p() }),
        );
        let sync_iterator = cast!(
            self,
            self.base_torque_generated_exported_macros_assembler.LoadContextElementNoCell_3(
                context,
                AsyncFromSyncIteratorCloseSyncAndRethrowContext::SYNC_ITERATOR as i32
            ),
            Object,
            JSReceiver
        );
        // iterator.next field is not used by IteratorCloseOnException.
        let sync_iterator_record = TorqueStructIteratorRecord { object: sync_iterator, next: TNode::new() };
        self.base_torque_generated_exported_macros_assembler
            .IteratorCloseOnException(context, sync_iterator_record.object);
        self.return_(self.call_runtime_with_arg::<Object>(
            FunctionId::ReThrow,
            TNode::from_t_node_context(context),
            error,
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { AsyncFromSyncBuiltinsAssembler::destroy(self); }
}

impl Generate {
    pub unsafe fn AsyncFromSyncIteratorCloseSyncAndRethrow(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AsyncFromSyncIteratorCloseSyncAndRethrowAssembler::construct(state));
        state.set_initial_debug_information(
            c"AsyncFromSyncIteratorCloseSyncAndRethrow".p(),
            c"../../src/builtins/builtins-async-iterator-gen.cc".p(),
            433,
        );
        assembler.emit_builtin_prolog(builtin::AsyncFromSyncIteratorCloseSyncAndRethrow);
        assembler.generate_async_from_sync_iterator_close_sync_and_rethrow_impl();
    }
}

impl AsyncFromSyncIteratorCloseSyncAndRethrowAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        AsyncFromSyncBuiltinsAssembler::construct(self, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_41,
        loc: SourceLocation,
    ) -> TNode<T> {
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

impl rt::Destroy for AsyncFromSyncIteratorCloseSyncAndRethrowAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AsyncFromSyncIteratorCloseSyncAndRethrowAssembler) {
        AsyncFromSyncIteratorCloseSyncAndRethrowAssembler::destroy(&*this)
    }
}
