// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-async-iterator-gen.cc

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::experimental::redline::commands::{minimize_command, selftest_selection};
use crate::gen_::torque_generated::csa_types::TorqueStructIteratorRecord;
use crate::gen_::torque_generated::exported_macros_assembler::TorqueGeneratedExportedMacrosAssembler;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::functional::{function_2, function_58, function_94};
use crate::lib::optional::{NULLOPT, optional};
use crate::lib::source_location::source_location;
use crate::lib::tuple::{TupleBooleanTNodeRef, tie};
use crate::lib::utility::{PairObjectTNodeBoolean, make_pair};
use crate::src::builtins::builtins::Generate;
use crate::src::builtins::builtins_async_gen::AsyncBuiltinsAssembler;
use crate::src::builtins::builtins_descriptors::{
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_41,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_72,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_73,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_74,
};
use crate::src::builtins::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_1084_VALUE, SOURCE_LOCATION_IMPL_1198_VALUE, SOURCE_LOCATION_IMPL_1241_VALUE,
    SOURCE_LOCATION_IMPL_1339_VALUE, SOURCE_LOCATION_IMPL_1536_VALUE, SOURCE_LOCATION_IMPL_1583_VALUE,
    SOURCE_LOCATION_IMPL_1817_VALUE, SOURCE_LOCATION_IMPL_1916_VALUE,
};
use crate::src::codegen::code_stub_assembler::{CodeStubArguments, CodeStubAssembler};
use crate::src::codegen::define_code_stub_assembler_macros::bind_3;
use crate::src::codegen::tnode::{
    Int32T, IntegralT, PHI_MACHINE_REPRESENTATION_OF_JS_ANY, PHI_MACHINE_REPRESENTATION_OF_OBJECT, TNode, Word32T,
    WordT,
};
use crate::src::common::globals::{BranchHint, GotoHint, int31_t};
use crate::src::common::message_template::MessageTemplate;
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerCheckedNode, CodeAssemblerLabel, CodeAssemblerLabelType, CodeAssemblerState, Parameter,
    ScopedExceptionHandler, TypedCodeAssemblerVariable,
};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::Handle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::contexts::{Context, ContextField, NativeContext};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSAsyncFromSyncIterator, JSIteratorResult, JSReceiver};
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::name::Name;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::{Boolean, True, Undefined};
use crate::src::objects::string::{InternalizedString, String};
use crate::src::objects::tagged::ReadOnly;
use crate::src::objects::union::{UnionHeapNumberBigInt, UnionHeapObject, UnionObject};
use crate::src::roots::roots::RootIndex;
use crate::src::runtime::runtime::FunctionId;
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncFromSyncBuiltinsAssembler {
    pub base: AsyncBuiltinsAssembler,
}

impl AsyncFromSyncBuiltinsAssembler {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { AsyncBuiltinsAssembler::destroy(this as *mut AsyncBuiltinsAssembler); }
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
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        AsyncBuiltinsAssembler::construct(this as *mut AsyncBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn generate_async_from_sync_iterator_method(
        this: *mut Self,
        args: *mut CodeStubArguments,
        context: TNode<Context>,
        iterator: TNode<Object>,
        sent_value: TNode<Object>,
        name: Handle<String>,
        if_method_undefined: *const function_94,
        operation_name: *const i8,
        close_on_rejection: CloseOnRejectionOption,
        reject_label_type: CodeAssemblerLabelType,
        initial_exception_value: optional<TNode<Object>>,
    ) {
        let get_method =
            AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure { this_: this, context, name };
        {
            rt::temp!(t, function_58);
            function_58::construct_2::<AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure>(
                t.p(),
                get_method,
            );
            Self::generate_async_from_sync_iterator_method_fn(
                this,
                args,
                context,
                iterator,
                sent_value,
                t.live(),
                if_method_undefined,
                operation_name,
                close_on_rejection,
                reject_label_type,
                initial_exception_value,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure {
    pub this_: *mut AsyncFromSyncBuiltinsAssembler,
    pub context: TNode<Context>,
    pub name: Handle<String>,
}

impl AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, sync_iterator: TNode<JSReceiver>) -> TNode<UnionHeapNumberBigInt> {
        CodeStubAssembler::get_property(
            &raw mut (*(*this).this_).base.base.base,
            (*this).context,
            TNode::<UnionHeapNumberBigInt>::from_t_node_js_receiver(sync_iterator),
            Handle::<Name>::from_handle::<String>((*this).name),
        )
    }
}

impl minimize_command::Call<TNode<JSReceiver>, TNode<UnionHeapNumberBigInt>, 0, (), 0>
    for AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure
{
    #[inline(always)]
    unsafe fn call(this: *const Self, sync_iterator: TNode<JSReceiver>) -> TNode<UnionHeapNumberBigInt> {
        AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure::call(this, sync_iterator)
    }
}

impl AsyncFromSyncBuiltinsAssembler {
    /// This implements common steps found in various AsyncFromSyncIterator prototype
    /// methods followed by
    /// https://tc39.es/ecma262/#sec-asyncfromsynciteratorcontinuation. The
    /// differences between the various prototype methods are handled by the
    /// get_method and if_method_undefined callbacks.
    pub unsafe fn generate_async_from_sync_iterator_method_fn(
        this: *mut Self,
        args: *mut CodeStubArguments,
        context: TNode<Context>,
        iterator: TNode<Object>,
        sent_value: TNode<Object>,
        get_method: *const function_58,
        if_method_undefined: *const function_94,
        operation_name: *const i8,
        close_on_rejection: CloseOnRejectionOption,
        reject_label_type: CodeAssemblerLabelType,
        mut initial_exception_value: optional<TNode<Object>>,
    ) {
        let native_context = CodeStubAssembler::load_native_context(&raw mut (*this).base.base.base, context);
        let promise = TorqueGeneratedExportedMacrosAssembler::NewJSPromise_2(
            &raw mut (*this).base.base.base.base_torque_generated_exported_macros_assembler,
            context,
        );
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_exception = TypedCodeAssemblerVariable::<Object>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(
                if initial_exception_value.to_bool() {
                    *optional::<TNode<Object>>::deref_mut(&raw mut initial_exception_value)
                } else {
                    TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
                        &raw mut (*this).base.base.base,
                    ))
                },
                &raw mut (*this).base.base.base.base_code_assembler
            )
        );
        rt::object!(
            maybe_close_sync_then_reject_promise =
                CodeAssemblerLabel::construct(&raw mut (*this).base.base.base.base_code_assembler, reject_label_type)
        );
        rt::object!(
            maybe_close_sync_if_not_done_then_reject_promise =
                CodeAssemblerLabel::construct(&raw mut (*this).base.base.base.base_code_assembler, reject_label_type)
        );
        // At this time %AsyncFromSyncIterator% does not escape to user code, and so
        // cannot be called with an incompatible receiver.
        CodeStubAssembler::fast_check(
            &raw mut (*this).base.base.base,
            CodeStubAssembler::has_instance_type(
                &raw mut (*this).base.base.base,
                <CodeAssemblerCheckedNode<Object, true>>::to_heap_object_t_node(&mut CodeAssembler::cast_t_node::<
                    Object,
                >(
                    &raw mut (*this).base.base.base.base_code_assembler,
                    iterator,
                    rt::EMPTY.as_ptr(),
                )),
                instance_types::JS_ASYNC_FROM_SYNC_ITERATOR_TYPE,
            ),
        );
        let async_iterator = <CodeAssemblerCheckedNode<Object, true>>::to_js_async_from_sync_iterator_t_node(
            &mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base.base.base_code_assembler,
                iterator,
                rt::EMPTY.as_ptr(),
            ),
        );
        let sync_iterator = CodeStubAssembler::load_object_field_js_receiver(
            &raw mut (*this).base.base.base,
            TNode::<HeapObject>::from_t_node_js_async_from_sync_iterator(async_iterator),
            offset_of!(JSAsyncFromSyncIterator, sync_iterator) as i32,
        );
        let method = function_58::call_2(get_method, sync_iterator);
        if function_94::to_bool(if_method_undefined) {
            rt::object!(
                if_isnotundefined = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base.base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_null_or_undefined(
                    &raw mut (*this).base.base.base,
                    method,
                )),
                if_isnotundefined,
                GotoHint::None,
            );
            function_94::call_native_context(
                if_method_undefined,
                native_context,
                promise,
                sync_iterator,
                maybe_close_sync_then_reject_promise,
            );
            bind_3!(this, if_isnotundefined);
        }
        rt::object!(
            TypedCodeAssemblerVariable<UnionHeapNumberBigInt>,
            iter_result = TypedCodeAssemblerVariable::<UnionHeapNumberBigInt>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_JS_ANY as u8 },
            >(&raw mut (*this).base.base.base.base_code_assembler)
        );
        {
            rt::object!(
                has_sent_value = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base.base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                no_sent_value = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base.base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                merge = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base.base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                handler = ScopedExceptionHandler::construct_code_assembler_label(
                    &raw mut (*this).base.base.base.base_code_assembler,
                    maybe_close_sync_then_reject_promise,
                    var_exception
                )
            );
            CodeAssembler::branch_integral_t(
                &raw mut (*this).base.base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::int_ptr_greater_than(
                    &raw mut (*this).base.base.base.base_code_assembler,
                    TNode::<WordT>::from_t_node_int_ptr_t(CodeStubArguments::get_length_without_receiver(args)),
                    TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                        &raw mut (*this).base.base.base.base_code_assembler,
                        Self::VALUE_OR_REASON_ARG as isize,
                    )),
                )),
                has_sent_value,
                no_sent_value,
                BranchHint::None,
            );
            bind_3!(this, has_sent_value);
            TypedCodeAssemblerVariable::<UnionHeapNumberBigInt>::assign(
                iter_result,
                CodeStubAssembler::call::<Object>(
                    &raw mut (*this).base.base.base,
                    context,
                    method,
                    sync_iterator,
                    sent_value,
                ),
            );
            CodeAssembler::goto(&raw mut (*this).base.base.base.base_code_assembler, merge);
            bind_3!(this, no_sent_value);
            TypedCodeAssemblerVariable::<UnionHeapNumberBigInt>::assign(
                iter_result,
                CodeStubAssembler::call_object(&raw mut (*this).base.base.base, context, method, sync_iterator),
            );
            CodeAssembler::goto(&raw mut (*this).base.base.base.base_code_assembler, merge);
            bind_3!(this, merge);
        }
        let mut value = TNode::<Object>::new();
        let mut done = TNode::<Boolean>::new();
        let mut t = Self::load_iterator_result(
            this,
            context,
            native_context,
            TypedCodeAssemblerVariable::<UnionHeapNumberBigInt>::value(iter_result),
            maybe_close_sync_then_reject_promise,
            var_exception,
        );
        TupleBooleanTNodeRef::assign_pair(
            &mut tie::<*mut TNode<Object>, *mut TNode<Boolean>>(&raw mut value, &raw mut done),
            &raw mut t,
        );
        let promise_fun =
            <CodeAssemblerCheckedNode<Object, true>>::to_js_function_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base.base.base_code_assembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_3(
                    &raw mut (*this).base.base.base.base_torque_generated_exported_macros_assembler,
                    TNode::<Context>::from_t_node_native_context(native_context),
                    ContextField::PROMISE_FUNCTION_INDEX as i32,
                ),
                rt::EMPTY.as_ptr(),
            ));
        // 6. Let valueWrapper be PromiseResolve(%Promise%, « value »).
        //    IfAbruptRejectPromise(valueWrapper, promiseCapability).
        let value_wrapper: TNode<Object> = {
            rt::object!(
                handler = ScopedExceptionHandler::construct_code_assembler_label(
                    &raw mut (*this).base.base.base.base_code_assembler,
                    maybe_close_sync_if_not_done_then_reject_promise,
                    var_exception
                )
            );
            CodeAssembler::call_builtin::<JSFunction, Object, Object>(
                &raw mut (*this).base.base.base.base_code_assembler,
                builtin::PromiseResolve,
                TNode::<Object>::from_t_node_native_context(native_context),
                promise_fun,
                value,
            )
        };
        // 10. Let onFulfilled be CreateBuiltinFunction(unwrap, 1, "", « »).
        let on_fulfilled =
            AsyncBuiltinsAssembler::create_unwrap_closure(this as *mut AsyncBuiltinsAssembler, native_context, done);
        // 12. If done is true, or if closeOnRejection is false, then
        //   a. Let onRejected be undefined.
        // 13. Else,
        //   [...]
        //   b. Let onRejected be CreateBuiltinFunction(closeIterator, 1, "", « »).
        let on_rejected: TNode<Object> = if matches!(close_on_rejection, CloseOnRejectionOption::CloseOnRejection) {
            {
                rt::temp!(t_2, function_2<TNode<Object>>);
                rt::temp!(t_3, function_2<TNode<Object>>);
                CodeStubAssembler::select::<Object, { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 }>(
                    &raw mut (*this).base.base.base,
                    CodeStubAssembler::is_true(
                        &raw mut (*this).base.base.base,
                        TNode::<Object>::from_t_node_boolean(done),
                        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1241_VALUE.p() }),
                    ),
                    {
                        function_2::<TNode<Object>>::construct::<
                            AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure_3,
                        >(
                            t_2.p(),
                            AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure_3 { this_: this },
                        );
                        t_2.live()
                    },
                    {
                        function_2::<TNode<Object>>::construct::<
                            AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure_2,
                        >(
                            t_3.p(),
                            AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure_2 {
                                this_: this,
                                native_context,
                                sync_iterator,
                            },
                        );
                        t_3.live()
                    },
                    BranchHint::None,
                )
            }
        } else {
            TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
                &raw mut (*this).base.base.base,
            ))
        };
        // 14. Perform ! PerformPromiseThen(valueWrapper,
        //     onFulfilled, onRejected, promiseCapability).
        CodeStubArguments::pop_and_return(
            args,
            CodeAssembler::call_builtin_t_node_builtin::<Object, JSFunction, Object, JSPromise, UnionHeapNumberBigInt>(
                &raw mut (*this).base.base.base.base_code_assembler,
                builtin::PerformPromiseThen,
                TNode::<Object>::from_t_node_context(context),
                value_wrapper,
                on_fulfilled,
                on_rejected,
                promise,
            ),
        );
        rt::object!(
            reject_promise = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        bind_3!(this, maybe_close_sync_if_not_done_then_reject_promise);
        if matches!(close_on_rejection, CloseOnRejectionOption::CloseOnRejection) {
            CodeAssembler::goto_if(
                &raw mut (*this).base.base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_false(
                    &raw mut (*this).base.base.base,
                    TNode::<Object>::from_t_node_boolean(done),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1084_VALUE.p() }),
                )),
                maybe_close_sync_then_reject_promise,
                GotoHint::None,
            );
        }
        CodeAssembler::goto(&raw mut (*this).base.base.base.base_code_assembler, reject_promise);
        bind_3!(this, maybe_close_sync_then_reject_promise);
        if matches!(close_on_rejection, CloseOnRejectionOption::CloseOnRejection) {
            // 7. If valueWrapper is an abrupt completion, done is false, and
            //    closeOnRejection is true, then
            //   a. Set valueWrapper to Completion(IteratorClose(syncIteratorRecord,
            //      valueWrapper)).
            let sync_iterator_record =
                TorqueStructIteratorRecord { object: sync_iterator, next: TNode::<UnionHeapNumberBigInt>::new() };
            TorqueGeneratedExportedMacrosAssembler::IteratorCloseOnException(
                &raw mut (*this).base.base.base.base_torque_generated_exported_macros_assembler,
                context,
                sync_iterator_record.object,
            );
        }
        CodeAssembler::goto(&raw mut (*this).base.base.base.base_code_assembler, reject_promise);
        bind_3!(this, reject_promise);
        let exception = TypedCodeAssemblerVariable::<Object>::value(var_exception);
        CodeAssembler::call_builtin_t_node_object::<JSPromise, Object, ReadOnly<True>, Object>(
            &raw mut (*this).base.base.base.base_code_assembler,
            builtin::RejectPromise,
            TNode::<Object>::from_t_node_context(context),
            promise,
            exception,
            CodeStubAssembler::true_constant(&raw mut (*this).base.base.base),
        );
        CodeStubArguments::pop_and_return(args, TNode::<UnionHeapNumberBigInt>::from_t_node_js_promise(promise));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure_3 {
    pub this_: *mut AsyncFromSyncBuiltinsAssembler,
}

impl AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<ReadOnly<Undefined>> {
        CodeStubAssembler::undefined_constant(&raw mut (*(*this).this_).base.base.base)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure_2 {
    pub this_: *mut AsyncFromSyncBuiltinsAssembler,
    pub native_context: TNode<NativeContext>,
    pub sync_iterator: TNode<JSReceiver>,
}

impl AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<JSFunction> {
        AsyncFromSyncBuiltinsAssembler::create_async_from_sync_iterator_close_sync_and_rethrow_closure(
            (*this).this_,
            (*this).native_context,
            (*this).sync_iterator,
        )
    }
}

impl selftest_selection::Call<TNode<ReadOnly<Undefined>>, 0>
    for AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure_3
{
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<ReadOnly<Undefined>> {
        AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure_3::call(this)
    }
}

impl selftest_selection::Call<TNode<JSFunction>, 0>
    for AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure_2
{
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<JSFunction> {
        AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure_2::call(this)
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
        this: *mut Self,
        context: TNode<Context>,
        native_context: TNode<NativeContext>,
        iter_result: TNode<UnionHeapNumberBigInt>,
        if_exception: *mut CodeAssemblerLabel,
        var_exception: *mut TypedCodeAssemblerVariable<Object>,
    ) -> PairObjectTNodeBoolean {
        rt::object!(
            if_fastpath = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_slowpath = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            merge = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            to_boolean = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            done = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_notanobject = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                &raw mut (*this).base.base.base,
                TNode::<UnionHeapObject>::from_t_node_js_any(iter_result),
            )),
            if_notanobject,
            GotoHint::None,
        );
        let iter_result_map = CodeStubAssembler::load_map(
            &raw mut (*this).base.base.base,
            <CodeAssemblerCheckedNode<UnionHeapNumberBigInt, true>>::to_heap_object_t_node(
                &mut CodeAssembler::cast_t_node::<UnionHeapNumberBigInt>(
                    &raw mut (*this).base.base.base.base_code_assembler,
                    iter_result,
                    rt::EMPTY.as_ptr(),
                ),
            ),
        );
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::js_any_is_not_primitive_map(
                &raw mut (*this).base.base.base,
                iter_result_map,
            )),
            if_notanobject,
            GotoHint::None,
        );
        let fast_iter_result_map = TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_3(
            &raw mut (*this).base.base.base.base_torque_generated_exported_macros_assembler,
            TNode::<Context>::from_t_node_native_context(native_context),
            ContextField::ITERATOR_RESULT_MAP_INDEX as i32,
        );
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_value = TypedCodeAssemblerVariable::<Object>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 }>(
                &raw mut (*this).base.base.base.base_code_assembler
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_done = TypedCodeAssemblerVariable::<Object>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 }>(
                &raw mut (*this).base.base.base.base_code_assembler
            )
        );
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                &raw mut (*this).base.base.base,
                TNode::<UnionObject>::from_t_node_map(iter_result_map),
                TNode::<UnionObject>::from_t_node_object(fast_iter_result_map),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1817_VALUE.p() }),
            )),
            if_fastpath,
            if_slowpath,
            BranchHint::None,
        );
        bind_3!(this, if_fastpath);
        let fast_iter_result = <CodeAssemblerCheckedNode<UnionHeapNumberBigInt, true>>::to_js_object_t_node(
            &mut CodeAssembler::cast_t_node::<UnionHeapNumberBigInt>(
                &raw mut (*this).base.base.base.base_code_assembler,
                iter_result,
                rt::EMPTY.as_ptr(),
            ),
        );
        TypedCodeAssemblerVariable::<Object>::assign(
            var_done,
            CodeStubAssembler::load_object_field(
                &raw mut (*this).base.base.base,
                TNode::<HeapObject>::from_t_node_js_object(fast_iter_result),
                JSIteratorResult::DONE_OFFSET as i32,
            ),
        );
        TypedCodeAssemblerVariable::<Object>::assign(
            var_value,
            CodeStubAssembler::load_object_field(
                &raw mut (*this).base.base.base,
                TNode::<HeapObject>::from_t_node_js_object(fast_iter_result),
                JSIteratorResult::VALUE_OFFSET as i32,
            ),
        );
        CodeAssembler::goto(&raw mut (*this).base.base.base.base_code_assembler, merge);
        bind_3!(this, if_slowpath);
        {
            rt::object!(
                handler = ScopedExceptionHandler::construct_code_assembler_label(
                    &raw mut (*this).base.base.base.base_code_assembler,
                    if_exception,
                    var_exception
                )
            );
            // Let nextDone be iterator_complete(nextResult).
            // IfAbruptRejectPromise(nextDone, promiseCapability).
            let iter_result_done = TNode::<Object>::from_t_node_js_any(CodeStubAssembler::get_property(
                &raw mut (*this).base.base.base,
                context,
                iter_result,
                Handle::<Name>::from_handle::<InternalizedString>(FactoryBase::<Factory>::done_string::<Isolate>(
                    CodeAssembler::factory(&raw const (*this).base.base.base.base_code_assembler)
                        as *mut FactoryBase<Factory>,
                )),
            ));
            // Let nextValue be IteratorValue(nextResult).
            // IfAbruptRejectPromise(nextValue, promiseCapability).
            let iter_result_value = TNode::<Object>::from_t_node_js_any(CodeStubAssembler::get_property(
                &raw mut (*this).base.base.base,
                context,
                iter_result,
                Handle::<Name>::from_handle::<InternalizedString>(FactoryBase::<Factory>::value_string(
                    CodeAssembler::factory(&raw const (*this).base.base.base.base_code_assembler)
                        as *mut FactoryBase<Factory>,
                )),
            ));
            TypedCodeAssemblerVariable::<Object>::assign(var_value, iter_result_value);
            TypedCodeAssemblerVariable::<Object>::assign(var_done, iter_result_done);
            CodeAssembler::goto(&raw mut (*this).base.base.base.base_code_assembler, merge);
        }
        bind_3!(this, if_notanobject);
        // Sync iterator result is not an object --- Produce a type_error and jump
        // to the `if_exception` path.
        let error = TNode::<Object>::from_t_node_heap_object(CodeStubAssembler::make_type_error_js_any(
            &raw mut (*this).base.base.base,
            MessageTemplate::IteratorResultNotAnObject,
            context,
            iter_result,
        ));
        TypedCodeAssemblerVariable::<Object>::assign(var_exception, error);
        CodeAssembler::goto(&raw mut (*this).base.base.base.base_code_assembler, if_exception);
        bind_3!(this, merge);
        // Ensure `iterResult.done` is a Boolean.
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                &raw mut (*this).base.base.base,
                TNode::<UnionHeapObject>::from_t_node_object(TypedCodeAssemblerVariable::<Object>::value(var_done)),
            )),
            to_boolean,
            GotoHint::None,
        );
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_boolean(
                &raw mut (*this).base.base.base,
                <CodeAssemblerCheckedNode<Object, true>>::to_heap_object_t_node(&mut CodeAssembler::cast_t_node::<
                    Object,
                >(
                    &raw mut (*this).base.base.base.base_code_assembler,
                    TypedCodeAssemblerVariable::<Object>::value(var_done),
                    rt::EMPTY.as_ptr(),
                )),
            )),
            done,
            to_boolean,
            BranchHint::None,
        );
        bind_3!(this, to_boolean);
        let result = CodeAssembler::call_builtin_object::<Object>(
            &raw mut (*this).base.base.base.base_code_assembler,
            builtin::ToBoolean,
            TNode::<Object>::from_t_node_context(context),
            TypedCodeAssemblerVariable::<Object>::value(var_done),
        );
        TypedCodeAssemblerVariable::<Object>::assign(var_done, result);
        CodeAssembler::goto(&raw mut (*this).base.base.base.base_code_assembler, done);
        bind_3!(this, done);
        PairObjectTNodeBoolean::from_pair_move_object(&mut make_pair::<
            TNode<Object>,
            CodeAssemblerCheckedNode<Object, true>,
        >(
            TypedCodeAssemblerVariable::<Object>::value(var_value),
            CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base.base.base_code_assembler,
                TypedCodeAssemblerVariable::<Object>::value(var_done),
                rt::EMPTY.as_ptr(),
            ),
        ))
    }

    pub unsafe fn create_async_from_sync_iterator_close_sync_and_rethrow_closure(
        this: *mut Self,
        native_context: TNode<NativeContext>,
        sync_iterator: TNode<JSReceiver>,
    ) -> TNode<JSFunction> {
        let closure_context =
            Self::allocate_async_from_sync_iterator_close_sync_and_rethrow_context(this, native_context, sync_iterator);
        CodeStubAssembler::allocate_root_function_with_context_root_index(
            &raw mut (*this).base.base.base,
            RootIndex::AsyncFromSyncIteratorCloseSyncAndRethrowSharedFun,
            closure_context,
            optional::<TNode<NativeContext>>::from_v_ref(native_context),
        )
    }

    pub unsafe fn allocate_async_from_sync_iterator_close_sync_and_rethrow_context(
        this: *mut Self,
        native_context: TNode<NativeContext>,
        sync_iterator: TNode<JSReceiver>,
    ) -> TNode<Context> {
        let context = TorqueGeneratedExportedMacrosAssembler::AllocateSyntheticFunctionContext(
            &raw mut (*this).base.base.base.base_torque_generated_exported_macros_assembler,
            native_context,
            int31_t::new(AsyncFromSyncIteratorCloseSyncAndRethrowContext::LENGTH as i32),
        );
        CodeStubAssembler::store_context_element_no_write_barrier(
            &raw mut (*this).base.base.base,
            context,
            AsyncFromSyncIteratorCloseSyncAndRethrowContext::SYNC_ITERATOR as i32,
            TNode::<Object>::from_t_node_js_receiver(sync_iterator),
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

impl AsyncFromSyncIteratorPrototypeNextAssembler {
    pub unsafe fn generate_async_from_sync_iterator_prototype_next_impl(this: *mut Self) {
        let argc = CodeAssembler::change_int32_to_int_ptr(
            &raw mut (*this).base.base.base.base.base_code_assembler,
            TNode::<Word32T>::from_t_node_int32_t(Self::unchecked_parameter(
                this,
                BuiltinArrayIncludesInterfaceDescriptorParameterIndices_72::JSActualArgumentsCount,
            )),
        );
        rt::local!(args = CodeStubArguments::construct(&raw mut (*this).base.base.base.base, argc));
        let iterator = TNode::<Object>::from_t_node_js_any(CodeStubArguments::get_receiver(args));
        let value = TNode::<Object>::from_t_node_js_any(CodeStubArguments::get_optional_argument_value_i32(
            args,
            AsyncFromSyncBuiltinsAssembler::VALUE_OR_REASON_ARG,
        ));
        let context = Self::parameter(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_72::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1583_VALUE.p() }),
        );
        let get_method = GenerateAsyncFromSyncIteratorPrototypeNextImplClosure { this_: this, iterator };
        {
            rt::temp!(t, function_58);
            rt::temp!(t_2, function_94);
            function_58::construct_2::<GenerateAsyncFromSyncIteratorPrototypeNextImplClosure>(t.p(), get_method);
            AsyncFromSyncBuiltinsAssembler::generate_async_from_sync_iterator_method_fn(
                this as *mut AsyncFromSyncBuiltinsAssembler,
                args,
                context,
                iterator,
                value,
                t.live(),
                {
                    *t_2.p() = function_94::new();
                    t_2.live()
                },
                c"[Async-from-Sync Iterator].prototype.next".as_ptr(),
                CloseOnRejectionOption::CloseOnRejection,
                CodeAssemblerLabelType::Deferred,
                optional::<TNode<Object>>::from_nullopt_t(NULLOPT),
            );
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        AsyncFromSyncBuiltinsAssembler::destroy(this as *mut AsyncFromSyncBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn AsyncFromSyncIteratorPrototypeNext(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-%asyncfromsynciteratorprototype%.next
        rt::object!(assembler = AsyncFromSyncIteratorPrototypeNextAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"AsyncFromSyncIteratorPrototypeNext".as_ptr(),
            c"../../src/builtins/builtins-async-iterator-gen.cc".as_ptr(),
            325,
        );
        CodeStubAssembler::emit_builtin_prolog(
            &raw mut (*assembler).base.base.base.base,
            builtin::AsyncFromSyncIteratorPrototypeNext,
        );
        AsyncFromSyncIteratorPrototypeNextAssembler::generate_async_from_sync_iterator_prototype_next_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateAsyncFromSyncIteratorPrototypeNextImplClosure {
    pub this_: *mut AsyncFromSyncIteratorPrototypeNextAssembler,
    pub iterator: TNode<Object>,
}

impl GenerateAsyncFromSyncIteratorPrototypeNextImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, unused: TNode<JSReceiver>) -> TNode<Object> {
        CodeStubAssembler::load_object_field(
            &raw mut (*(*this).this_).base.base.base.base,
            <CodeAssemblerCheckedNode<Object, true>>::to_heap_object_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*(*this).this_).base.base.base.base.base_code_assembler,
                (*this).iterator,
                rt::EMPTY.as_ptr(),
            )),
            offset_of!(JSAsyncFromSyncIterator, next) as i32,
        )
    }
}

impl AsyncFromSyncIteratorPrototypeNextAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        AsyncFromSyncBuiltinsAssembler::construct(this as *mut AsyncFromSyncBuiltinsAssembler, state);
        // https://tc39.es/ecma262/#sec-%asyncfromsynciteratorprototype%.next
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_72,
        loc: SourceLocation,
    ) -> TNode<Context> {
        // https://tc39.es/ecma262/#sec-%asyncfromsynciteratorprototype%.next
        CodeAssembler::parameter_context(&raw mut (*this).base.base.base.base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_72,
    ) -> TNode<Int32T> {
        // https://tc39.es/ecma262/#sec-%asyncfromsynciteratorprototype%.next
        CodeAssembler::unchecked_parameter::<Int32T>(
            &raw mut (*this).base.base.base.base.base_code_assembler,
            index as i32,
        )
    }
}

impl rt::Destroy for AsyncFromSyncIteratorPrototypeNextAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AsyncFromSyncIteratorPrototypeNextAssembler) {
        AsyncFromSyncIteratorPrototypeNextAssembler::destroy(this)
    }
}

impl minimize_command::Call<TNode<JSReceiver>, TNode<Object>, 0, (), 0>
    for GenerateAsyncFromSyncIteratorPrototypeNextImplClosure
{
    #[inline(always)]
    unsafe fn call(this: *const Self, unused: TNode<JSReceiver>) -> TNode<Object> {
        GenerateAsyncFromSyncIteratorPrototypeNextImplClosure::call(this, unused)
    }
}

/// https://tc39.es/ecma262/#sec-%asyncfromsynciteratorprototype%.return
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncFromSyncIteratorPrototypeReturnAssembler {
    pub base: AsyncFromSyncBuiltinsAssembler,
}

impl AsyncFromSyncIteratorPrototypeReturnAssembler {
    pub unsafe fn generate_async_from_sync_iterator_prototype_return_impl(this: *mut Self) {
        let argc = CodeAssembler::change_int32_to_int_ptr(
            &raw mut (*this).base.base.base.base.base_code_assembler,
            TNode::<Word32T>::from_t_node_int32_t(Self::unchecked_parameter(
                this,
                BuiltinArrayIncludesInterfaceDescriptorParameterIndices_73::JSActualArgumentsCount,
            )),
        );
        rt::local!(args = CodeStubArguments::construct(&raw mut (*this).base.base.base.base, argc));
        let iterator = TNode::<Object>::from_t_node_js_any(CodeStubArguments::get_receiver(args));
        let value = TNode::<Object>::from_t_node_js_any(CodeStubArguments::get_optional_argument_value_i32(
            args,
            AsyncFromSyncBuiltinsAssembler::VALUE_OR_REASON_ARG,
        ));
        let context = Self::parameter(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_73::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1536_VALUE.p() }),
        );
        let if_return_undefined =
            GenerateAsyncFromSyncIteratorPrototypeReturnImplClosure { this_: this, args, context, value };
        {
            rt::temp!(t, function_94);
            AsyncFromSyncBuiltinsAssembler::generate_async_from_sync_iterator_method(
                this as *mut AsyncFromSyncBuiltinsAssembler,
                args,
                context,
                iterator,
                value,
                Handle::<String>::from_handle::<InternalizedString>(FactoryBase::<Factory>::return_string::<Isolate>(
                    CodeAssembler::factory(&raw const (*this).base.base.base.base.base_code_assembler)
                        as *mut FactoryBase<Factory>,
                )),
                {
                    function_94::construct::<GenerateAsyncFromSyncIteratorPrototypeReturnImplClosure>(
                        t.p(),
                        if_return_undefined,
                    );
                    t.live()
                },
                c"[Async-from-Sync Iterator].prototype.return".as_ptr(),
                CloseOnRejectionOption::DoNotCloseOnRejection,
                CodeAssemblerLabelType::Deferred,
                optional::<TNode<Object>>::from_nullopt_t(NULLOPT),
            );
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        AsyncFromSyncBuiltinsAssembler::destroy(this as *mut AsyncFromSyncBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn AsyncFromSyncIteratorPrototypeReturn(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-%asyncfromsynciteratorprototype%.return
        rt::object!(assembler = AsyncFromSyncIteratorPrototypeReturnAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"AsyncFromSyncIteratorPrototypeReturn".as_ptr(),
            c"../../src/builtins/builtins-async-iterator-gen.cc".as_ptr(),
            345,
        );
        CodeStubAssembler::emit_builtin_prolog(
            &raw mut (*assembler).base.base.base.base,
            builtin::AsyncFromSyncIteratorPrototypeReturn,
        );
        AsyncFromSyncIteratorPrototypeReturnAssembler::generate_async_from_sync_iterator_prototype_return_impl(
            assembler,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateAsyncFromSyncIteratorPrototypeReturnImplClosure {
    pub this_: *mut AsyncFromSyncIteratorPrototypeReturnAssembler,
    pub args: *mut CodeStubArguments,
    pub context: TNode<Context>,
    pub value: TNode<Object>,
}

impl GenerateAsyncFromSyncIteratorPrototypeReturnImplClosure {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        native_context: TNode<NativeContext>,
        promise: TNode<JSPromise>,
        sync_iterator: TNode<JSReceiver>,
        if_exception: *mut CodeAssemblerLabel,
    ) {
        // If return is undefined, then
        // Let iterResult be ! CreateIterResultObject(value, true)
        let iter_result = CodeAssembler::call_builtin::<Object, ReadOnly<True>, Object>(
            &raw mut (*(*this).this_).base.base.base.base.base_code_assembler,
            builtin::CreateIterResultObject,
            TNode::<Object>::from_t_node_context((*this).context),
            (*this).value,
            CodeStubAssembler::true_constant(&raw mut (*(*this).this_).base.base.base.base),
        );
        // Perform ! Call(promiseCapability.[[Resolve]], undefined, « iterResult »).
        // IfAbruptRejectPromise(nextDone, promiseCapability).
        // Return promiseCapability.[[Promise]].
        CodeAssembler::call_builtin::<JSPromise, Object, Object>(
            &raw mut (*(*this).this_).base.base.base.base.base_code_assembler,
            builtin::ResolvePromise,
            TNode::<Object>::from_t_node_context((*this).context),
            promise,
            iter_result,
        );
        CodeStubArguments::pop_and_return(
            (*this).args,
            TNode::<UnionHeapNumberBigInt>::from_t_node_js_promise(promise),
        );
    }
}

impl AsyncFromSyncIteratorPrototypeReturnAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        AsyncFromSyncBuiltinsAssembler::construct(this as *mut AsyncFromSyncBuiltinsAssembler, state);
        // https://tc39.es/ecma262/#sec-%asyncfromsynciteratorprototype%.return
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_73,
        loc: SourceLocation,
    ) -> TNode<Context> {
        // https://tc39.es/ecma262/#sec-%asyncfromsynciteratorprototype%.return
        CodeAssembler::parameter_context(&raw mut (*this).base.base.base.base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_73,
    ) -> TNode<Int32T> {
        // https://tc39.es/ecma262/#sec-%asyncfromsynciteratorprototype%.return
        CodeAssembler::unchecked_parameter::<Int32T>(
            &raw mut (*this).base.base.base.base.base_code_assembler,
            index as i32,
        )
    }
}

impl rt::Destroy for AsyncFromSyncIteratorPrototypeReturnAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AsyncFromSyncIteratorPrototypeReturnAssembler) {
        AsyncFromSyncIteratorPrototypeReturnAssembler::destroy(this)
    }
}

pub trait Call: Sized {
    unsafe fn call(
        this: *const Self,
        native_context: TNode<NativeContext>,
        promise: TNode<JSPromise>,
        sync_iterator: TNode<JSReceiver>,
        if_exception: *mut CodeAssemblerLabel,
    );
}

impl Call for GenerateAsyncFromSyncIteratorPrototypeReturnImplClosure {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        native_context: TNode<NativeContext>,
        promise: TNode<JSPromise>,
        sync_iterator: TNode<JSReceiver>,
        if_exception: *mut CodeAssemblerLabel,
    ) {
        GenerateAsyncFromSyncIteratorPrototypeReturnImplClosure::call(
            this,
            native_context,
            promise,
            sync_iterator,
            if_exception,
        )
    }
}

/// https://tc39.es/ecma262/#sec-%asyncfromsynciteratorprototype%.throw
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncFromSyncIteratorPrototypeThrowAssembler {
    pub base: AsyncFromSyncBuiltinsAssembler,
}

impl AsyncFromSyncIteratorPrototypeThrowAssembler {
    pub unsafe fn generate_async_from_sync_iterator_prototype_throw_impl(this: *mut Self) {
        let argc = CodeAssembler::change_int32_to_int_ptr(
            &raw mut (*this).base.base.base.base.base_code_assembler,
            TNode::<Word32T>::from_t_node_int32_t(Self::unchecked_parameter(
                this,
                BuiltinArrayIncludesInterfaceDescriptorParameterIndices_74::JSActualArgumentsCount,
            )),
        );
        rt::local!(args = CodeStubArguments::construct(&raw mut (*this).base.base.base.base, argc));
        let iterator = TNode::<Object>::from_t_node_js_any(CodeStubArguments::get_receiver(args));
        let reason = TNode::<Object>::from_t_node_js_any(CodeStubArguments::get_optional_argument_value_i32(
            args,
            AsyncFromSyncBuiltinsAssembler::VALUE_OR_REASON_ARG,
        ));
        let context = Self::parameter(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_74::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1198_VALUE.p() }),
        );
        // 8. If throw is undefined, then
        let if_throw_undefined = GenerateAsyncFromSyncIteratorPrototypeThrowImplClosure { this_: this, args, context };
        {
            rt::temp!(t, function_94);
            AsyncFromSyncBuiltinsAssembler::generate_async_from_sync_iterator_method(
                this as *mut AsyncFromSyncBuiltinsAssembler,
                args,
                context,
                iterator,
                reason,
                Handle::<String>::from_handle::<InternalizedString>(FactoryBase::<Factory>::throw_string::<Isolate>(
                    CodeAssembler::factory(&raw const (*this).base.base.base.base.base_code_assembler)
                        as *mut FactoryBase<Factory>,
                )),
                {
                    function_94::construct::<GenerateAsyncFromSyncIteratorPrototypeThrowImplClosure>(
                        t.p(),
                        if_throw_undefined,
                    );
                    t.live()
                },
                c"[Async-from-Sync Iterator].prototype.throw".as_ptr(),
                CloseOnRejectionOption::CloseOnRejection,
                CodeAssemblerLabelType::NonDeferred,
                optional::<TNode<Object>>::from_v_2(reason),
            );
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        AsyncFromSyncBuiltinsAssembler::destroy(this as *mut AsyncFromSyncBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn AsyncFromSyncIteratorPrototypeThrow(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-%asyncfromsynciteratorprototype%.throw
        rt::object!(assembler = AsyncFromSyncIteratorPrototypeThrowAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"AsyncFromSyncIteratorPrototypeThrow".as_ptr(),
            c"../../src/builtins/builtins-async-iterator-gen.cc".as_ptr(),
            379,
        );
        CodeStubAssembler::emit_builtin_prolog(
            &raw mut (*assembler).base.base.base.base,
            builtin::AsyncFromSyncIteratorPrototypeThrow,
        );
        AsyncFromSyncIteratorPrototypeThrowAssembler::generate_async_from_sync_iterator_prototype_throw_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateAsyncFromSyncIteratorPrototypeThrowImplClosure {
    pub this_: *mut AsyncFromSyncIteratorPrototypeThrowAssembler,
    pub args: *mut CodeStubArguments,
    pub context: TNode<Context>,
}

impl GenerateAsyncFromSyncIteratorPrototypeThrowImplClosure {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        native_context: TNode<NativeContext>,
        promise: TNode<JSPromise>,
        sync_iterator: TNode<JSReceiver>,
        if_exception: *mut CodeAssemblerLabel,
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
            >(&raw mut (*(*this).this_).base.base.base.base.base_code_assembler)
        );
        rt::object!(
            done = CodeAssemblerLabel::construct(
                &raw mut (*(*this).this_).base.base.base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        {
            rt::object!(
                handler = ScopedExceptionHandler::construct_code_assembler_label(
                    &raw mut (*(*this).this_).base.base.base.base.base_code_assembler,
                    done,
                    var_reject_value
                )
            );
            let sync_iterator_record =
                TorqueStructIteratorRecord { object: sync_iterator, next: TNode::<UnionHeapNumberBigInt>::new() };
            TorqueGeneratedExportedMacrosAssembler::IteratorClose(
                &raw mut (*(*this).this_).base.base.base.base.base_torque_generated_exported_macros_assembler,
                (*this).context,
                sync_iterator_record,
            );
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
        TypedCodeAssemblerVariable::<Object>::assign(
            var_reject_value,
            TNode::<Object>::from_t_node_heap_object(CodeStubAssembler::make_type_error_message_template(
                &raw mut (*(*this).this_).base.base.base.base,
                MessageTemplate::ThrowMethodMissing,
                (*this).context,
            )),
        );
        CodeAssembler::goto(&raw mut (*(*this).this_).base.base.base.base.base_code_assembler, done);
        CodeStubAssembler::bind(&raw mut (*(*this).this_).base.base.base.base, done);
        CodeAssembler::call_builtin_t_node_object::<JSPromise, Object, ReadOnly<True>, Object>(
            &raw mut (*(*this).this_).base.base.base.base.base_code_assembler,
            builtin::RejectPromise,
            TNode::<Object>::from_t_node_context((*this).context),
            promise,
            TypedCodeAssemblerVariable::<Object>::value(var_reject_value),
            CodeStubAssembler::true_constant(&raw mut (*(*this).this_).base.base.base.base),
        );
        CodeStubArguments::pop_and_return(
            (*this).args,
            TNode::<UnionHeapNumberBigInt>::from_t_node_js_promise(promise),
        );
    }
}

impl AsyncFromSyncIteratorPrototypeThrowAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        AsyncFromSyncBuiltinsAssembler::construct(this as *mut AsyncFromSyncBuiltinsAssembler, state);
        // https://tc39.es/ecma262/#sec-%asyncfromsynciteratorprototype%.throw
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_74,
        loc: SourceLocation,
    ) -> TNode<Context> {
        // https://tc39.es/ecma262/#sec-%asyncfromsynciteratorprototype%.throw
        CodeAssembler::parameter_context(&raw mut (*this).base.base.base.base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_74,
    ) -> TNode<Int32T> {
        // https://tc39.es/ecma262/#sec-%asyncfromsynciteratorprototype%.throw
        CodeAssembler::unchecked_parameter::<Int32T>(
            &raw mut (*this).base.base.base.base.base_code_assembler,
            index as i32,
        )
    }
}

impl rt::Destroy for AsyncFromSyncIteratorPrototypeThrowAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AsyncFromSyncIteratorPrototypeThrowAssembler) {
        AsyncFromSyncIteratorPrototypeThrowAssembler::destroy(this)
    }
}

impl Call for GenerateAsyncFromSyncIteratorPrototypeThrowImplClosure {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        native_context: TNode<NativeContext>,
        promise: TNode<JSPromise>,
        sync_iterator: TNode<JSReceiver>,
        if_exception: *mut CodeAssemblerLabel,
    ) {
        GenerateAsyncFromSyncIteratorPrototypeThrowImplClosure::call(
            this,
            native_context,
            promise,
            sync_iterator,
            if_exception,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncFromSyncIteratorCloseSyncAndRethrowAssembler {
    pub base: AsyncFromSyncBuiltinsAssembler,
}

impl AsyncFromSyncIteratorCloseSyncAndRethrowAssembler {
    pub unsafe fn generate_async_from_sync_iterator_close_sync_and_rethrow_impl(this: *mut Self) {
        // https://tc39.es/ecma262/#sec-asyncfromsynciteratorcontinuation
        //
        // 13. [...]
        //   a. Let closeIterator be a new Abstract Closure with parameters (error)
        //      that captures syncIteratorRecord and performs the following steps
        //      when called:
        //        i. Return ? IteratorClose(syncIteratorRecord,
        //           ThrowCompletion(error)).

        let error = Self::parameter::<Object>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_41::Error,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1916_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_41::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1339_VALUE.p() }),
        );
        let sync_iterator =
            <CodeAssemblerCheckedNode<Object, true>>::to_js_receiver_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base.base.base.base_code_assembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_3(
                    &raw mut (*this).base.base.base.base.base_torque_generated_exported_macros_assembler,
                    context,
                    AsyncFromSyncIteratorCloseSyncAndRethrowContext::SYNC_ITERATOR as i32,
                ),
                rt::EMPTY.as_ptr(),
            ));
        // iterator.next field is not used by IteratorCloseOnException.
        let sync_iterator_record =
            TorqueStructIteratorRecord { object: sync_iterator, next: TNode::<UnionHeapNumberBigInt>::new() };
        TorqueGeneratedExportedMacrosAssembler::IteratorCloseOnException(
            &raw mut (*this).base.base.base.base.base_torque_generated_exported_macros_assembler,
            context,
            sync_iterator_record.object,
        );
        CodeAssembler::return_(
            &raw mut (*this).base.base.base.base.base_code_assembler,
            CodeAssembler::call_runtime_object_function_id_2::<Object>(
                &raw mut (*this).base.base.base.base.base_code_assembler,
                FunctionId::ReThrow,
                TNode::<Object>::from_t_node_context(context),
                error,
            ),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        AsyncFromSyncBuiltinsAssembler::destroy(this as *mut AsyncFromSyncBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn AsyncFromSyncIteratorCloseSyncAndRethrow(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AsyncFromSyncIteratorCloseSyncAndRethrowAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"AsyncFromSyncIteratorCloseSyncAndRethrow".as_ptr(),
            c"../../src/builtins/builtins-async-iterator-gen.cc".as_ptr(),
            433,
        );
        CodeStubAssembler::emit_builtin_prolog(
            &raw mut (*assembler).base.base.base.base,
            builtin::AsyncFromSyncIteratorCloseSyncAndRethrow,
        );
        AsyncFromSyncIteratorCloseSyncAndRethrowAssembler::generate_async_from_sync_iterator_close_sync_and_rethrow_impl(assembler);
    }
}

impl AsyncFromSyncIteratorCloseSyncAndRethrowAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        AsyncFromSyncBuiltinsAssembler::construct(this as *mut AsyncFromSyncBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_41,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(
            &raw mut (*this).base.base.base.base.base_code_assembler,
            index as i32,
            loc,
        )
    }
}

impl rt::Destroy for AsyncFromSyncIteratorCloseSyncAndRethrowAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AsyncFromSyncIteratorCloseSyncAndRethrowAssembler) {
        AsyncFromSyncIteratorCloseSyncAndRethrowAssembler::destroy(this)
    }
}
