// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-scopes.cc

use crate::include::v8_maybe::{Maybe, NULL_MAYBE, just, nothing};
use crate::lib::vector::VectorSharedFunctionInfoTagged;
use crate::src::base::flags::Flags;
use crate::src::base::logging::{check, check_eq};
use crate::src::base::vector::Vector;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{
    AllocationHint, AllocationType, InitializationFlag, LanguageMode, MaybeAssignedFlag, NewJSObjectType, ShouldThrow,
    StoreOrigin, VariableMode, is_lexical_variable_mode, is_strict,
};
use crate::src::common::message_template::MessageTemplate;
use crate::src::deoptimizer::translated_state::TranslatedState;
use crate::src::execution::arguments::RuntimeArguments;
use crate::src::execution::frames::JavaScriptStackFrameIterator;
use crate::src::execution::isolate::{
    Isolate, assign_return_failure_on_exception_5, assign_return_on_exception_2, maybe_return,
    return_result_or_failure, throw_new_error, throw_new_error_return_failure,
};
use crate::src::handles::handles::{
    DirectHandle, DirectHandleVector, Handle, HandleScope, Handle_2, direct_handle_tagged, handle,
};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::{ArrayStorageAllocationMode, JSFunctionBuilder};
use crate::src::heap::heap_write_barrier::WriteBarrierModeScope;
use crate::src::interpreter::bytecode_flags_and_tokens::TryFinallyContinuationToken;
use crate::src::objects::casting::cast;
use crate::src::objects::cell::Cell;
use crate::src::objects::contexts::{Context, ContextLookupFlags, ScriptContextTable};
use crate::src::objects::dependent_code::DependentCode;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::feedback_vector::ClosureFeedbackCellArray;
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::function_kind::is_derived_constructor;
use crate::src::objects::heap_object::{
    HeapObject, is_context, is_js_context_extension_object, is_js_global_object, is_js_global_object_heap_object,
    is_source_text_module, is_string,
};
use crate::src::objects::js_disposable_stack::{
    DisposableStackResourcesType, DisposableStackState, DisposeMethodCallType, DisposeMethodHint, JSDisposableStackBase,
};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{AccessorInfoHandling, JSGlobalObject, JSObject, JSReceiver};
use crate::src::objects::lookup::{LookupIterator, LookupIteratorConfiguration, LookupIteratorState};
use crate::src::objects::object_predicates::is_smi_object;
use crate::src::objects::objects::{EnforceDefineSemantics, Object, WriteBarrierMode};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::oddball_predicates::{
    is_exception_hole_object, is_null_or_undefined, is_tdz_hole_object, is_undefined_object,
};
use crate::src::objects::property_details::{ABSENT, DONT_DELETE, DONT_ENUM, NONE, PropertyAttributes, READ_ONLY};
use crate::src::objects::scope_info::{ScopeInfo, VariableLookupResult};
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::source_text_module::SourceTextModule;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedUnion};
use crate::src::objects::union::JSAny;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::runtime::runtime_utils::{ObjectPair, make_pair};
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::objects::heap_object::is_context_heap_object, src::objects::heap_object::is_js_function};

pub unsafe fn runtime_throw_const_assign_error(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_throw_const_assign_error_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_throw_const_assign_error_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    throw_new_error_return_failure!(isolate, new_type_error(MessageTemplate::ConstAssign));
}

pub unsafe fn runtime_throw_using_assign_error(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_throw_using_assign_error_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_throw_using_assign_error_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    throw_new_error_return_failure!(isolate, new_type_error(MessageTemplate::UsingAssign));
}

pub unsafe fn runtime_throw_await_using_assign_error(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_throw_await_using_assign_error_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_throw_await_using_assign_error_impl(
    args: RuntimeArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    throw_new_error_return_failure!(isolate, new_type_error(MessageTemplate::AwaitUsingAssign));
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RedeclarationType {
    SyntaxError = 0,
    TypeError = 1,
}

pub unsafe fn throw_redeclaration_error(
    isolate: Ptr<Isolate>,
    name: Handle_2<String>,
    redeclaration_type: RedeclarationType,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if matches!(redeclaration_type, RedeclarationType::SyntaxError) {
        throw_new_error_return_failure!(
            isolate,
            new_syntax_error_with_args_handle(MessageTemplate::VarRedeclaration, name)
        );
    } else {
        throw_new_error_return_failure!(
            isolate,
            new_type_error_with_args_string_handle(MessageTemplate::VarRedeclaration, name)
        );
    }
}

/// May throw a RedeclarationError.
pub unsafe fn declare_global(
    isolate: Ptr<Isolate>,
    global: DirectHandle<JSGlobalObject>,
    name: Handle_2<String>,
    value: Handle<Object>,
    mut attr: PropertyAttributes,
    is_var: bool,
    redeclaration_type: RedeclarationType,
) -> TaggedObject {
    let script_contexts =
        <DirectHandle<ScriptContextTable>>::with_object(global.native_context().script_context_table(), isolate);
    let mut lookup = rt::room!(VariableLookupResult);
    if script_contexts.lookup(DirectHandle::from_handle(name), lookup.p()) && is_lexical_variable_mode(lookup.mode) {
        // https://tc39.es/ecma262/#sec-globaldeclarationinstantiation 6.a:
        // If envRec.has_lexical_declaration(name) is true, throw a syntax_error
        // exception.
        return throw_redeclaration_error(isolate, name, RedeclarationType::SyntaxError);
    }
    // Do the lookup own properties only, see ES5 erratum.
    let mut lookup_config = LookupIteratorConfiguration::OWN_SKIP_INTERCEPTOR;
    if !is_var {
        // For function declarations, use the interceptor on the declaration. For
        // non-functions, use it only on initialization.
        lookup_config = LookupIteratorConfiguration::OWN;
    }
    rt::local!(
        it = LookupIterator::construct_with_lookup_start_object(
            isolate,
            DirectHandle::from_direct_handle_js_global_object(global),
            DirectHandle::from_handle_string(name),
            DirectHandle::from_direct_handle_js_global_object(global),
            lookup_config
        )
    );
    let maybe = JSReceiver::get_property_attributes(it);
    if maybe.is_nothing() {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    if it.is_found() {
        let old_attributes = maybe.from_just();
        // The name was declared before; check for conflicting re-declarations.

        // Skip var re-declarations.
        if is_var {
            return TaggedObject::from_tagged_impl(
                ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base,
            );
        }
        if (old_attributes & DONT_DELETE) != 0 {
            // Only allow reconfiguring globals to functions in user code (no
            // natives, which are marked as read-only).
            rt::dcheck!((attr & READ_ONLY) == 0);
            // Check whether we can reconfigure the existing property into a
            // function.
            if (old_attributes & READ_ONLY) as i32 != 0
                || (old_attributes & DONT_ENUM) as i32 != 0
                || matches!(it.state(), LookupIteratorState::ACCESSOR)
            {
                // ECMA-262 section 15.1.11 GlobalDeclarationInstantiation 5.d:
                // If hasRestrictedGlobal is true, throw a syntax_error exception.
                // ECMA-262 section 18.2.1.3 EvalDeclarationInstantiation 8.a.iv.1.b:
                // If fnDefinable is false, throw a type_error exception.
                return throw_redeclaration_error(isolate, name, redeclaration_type);
            }
            // If the existing property is not configurable, keep its attributes. Do
            attr = old_attributes;
        }
        // If the current state is ACCESSOR, this could mean it's an AccessorInfo
        // type property. We are not allowed to call into such setters during global
        // function declaration since this would break e.g., onload. Meaning
        // 'function onload() {}' would invalidly register that function as the
        // onload callback. To avoid this situation, we first delete the property
        // before readding it as a regular data property below.
        if matches!(it.state(), LookupIteratorState::ACCESSOR) {
            it.delete();
        }
    }
    if !is_var {
        it.restart();
    }
    // Define or redefine own property.
    if JSObject::define_own_property_ignore_attributes_object_handle(
        it,
        value,
        attr,
        AccessorInfoHandling::DONT_FORCE_FIELD,
        EnforceDefineSemantics::Set,
    )
    .is_empty()
    {
        rt::dcheck!(isolate.has_exception());
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_declare_module_exports(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_declare_module_exports_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_declare_module_exports_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let declarations = <DirectHandle<FixedArray>>::from_handle(args.at::<FixedArray, Handle_2<FixedArray>>(0));
    let closure = <DirectHandle<JSFunction>>::from_handle(args.at::<JSFunction, Handle_2<JSFunction>>(1));
    let closure_feedback_cell_array = <DirectHandle<ClosureFeedbackCellArray>>::with_object(
        if closure.has_feedback_vector() {
            closure.feedback_vector().closure_feedback_cell_array()
        } else {
            closure.closure_feedback_cell_array()
        },
        isolate,
    );
    let context = <DirectHandle<Context>>::with_object(isolate.context(), isolate);
    // DCHECK(context->is_module_context());
    let exports = <DirectHandle<FixedArray>>::with_object(
        cast::<SourceTextModule, HeapObject, _, Tagged<SourceTextModule>>(context.extension()).regular_exports(),
        isolate,
    );
    let length = *Ptr::to(&mut declarations.ulength()).value_move();
    let mut i: u32 = 0;
    let mut should_exit = !(i < length);
    let mut for_with_handle_limit = i.wrapping_add(1024);
    while !should_exit && {
        should_exit = true;
        true
    } {
        {
            let _loop_scope = rt::scoped(HandleScope::new(isolate));
            while i < length
                && (i < for_with_handle_limit || {
                    should_exit = false;
                    false
                })
            {
                let decl = declarations.get(i);
                let value = TaggedObject::new();
                let index: i32;
                if is_smi_object(decl) {
                    index = Smi::to_int(decl);
                    value.assign(ReadOnlyRoots::from_isolate(isolate).tdz_hole_value().base.base.base);
                } else {
                    let sfi = <DirectHandle<SharedFunctionInfo>>::with_object(
                        cast::<SharedFunctionInfo, Object, _, Tagged<SharedFunctionInfo>>(declarations.get(i)),
                        isolate,
                    );
                    i = i.wrapping_add(1);
                    let feedback_index = Smi::to_int(declarations.get(i));
                    i = i.wrapping_add(1);
                    index = Smi::to_int(declarations.get(i));
                    let feedback_cell = <DirectHandle<FeedbackCell>>::with_object(
                        closure_feedback_cell_array.get(feedback_index as u32),
                        isolate,
                    );
                    rt::local!(t, JSFunctionBuilder);
                    value.assign(
                        ({
                            t.construct(isolate, sfi, context);
                            t
                        })
                        .set_feedback_cell(feedback_cell)
                        .build()
                        .deref()
                        .base
                        .base,
                    );
                }
                cast::<Cell, Object, _, Tagged<Cell>>(exports.get(index.wrapping_sub(1) as u32))
                    .set_value(value, WriteBarrierMode::UPDATE_WRITE_BARRIER);
                i = i.wrapping_add(1);
            }
        }
        for_with_handle_limit = for_with_handle_limit.wrapping_add(1024);
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_declare_globals(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_declare_globals_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_declare_globals_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let declarations = <DirectHandle<FixedArray>>::from_handle(args.at::<FixedArray, Handle_2<FixedArray>>(0));
    let closure = <DirectHandle<JSFunction>>::from_handle(args.at::<JSFunction, Handle_2<JSFunction>>(1));
    let global = <DirectHandle<JSGlobalObject>>::from_handle(isolate.global_object());
    let context = <DirectHandle<Context>>::with_object(isolate.context(), isolate);
    let closure_feedback_cell_array = <DirectHandle<ClosureFeedbackCellArray>>::with_object(
        if closure.has_feedback_vector() {
            closure.feedback_vector().closure_feedback_cell_array()
        } else {
            closure.closure_feedback_cell_array()
        },
        isolate,
    );
    // Traverse the name/value pairs and set the properties.
    let length = *Ptr::to(&mut declarations.ulength()).value_move();
    let mut i: u32 = 0;
    let mut should_exit = !(i < length);
    let mut for_with_handle_limit = i.wrapping_add(1024);
    while !should_exit && {
        should_exit = true;
        true
    } {
        {
            let _loop_scope = rt::scoped(HandleScope::new(isolate));
            while i < length
                && (i < for_with_handle_limit || {
                    should_exit = false;
                    false
                })
            {
                let decl = Handle::<Object>::with_object_object(declarations.get(i), isolate);
                let is_var = is_string(decl.deref_object());
                let name: Handle_2<String>;
                let value: Handle<Object>;
                if is_var {
                    name = cast::<String, Object, _, Handle_2<String>>(decl);
                    value = Handle::<Object>::from_handle(isolate.factory().undefined_value());
                } else {
                    let sfi = <DirectHandle<SharedFunctionInfo>>::from_handle(cast::<
                        SharedFunctionInfo,
                        Object,
                        _,
                        Handle_2<SharedFunctionInfo>,
                    >(decl));
                    name = handle::<_, Handle_2<String>>(sfi.name(), isolate);
                    i += 1;
                    let index = Smi::to_int(declarations.get(i));
                    let feedback_cell = <DirectHandle<FeedbackCell>>::with_object(
                        closure_feedback_cell_array.get(index as u32),
                        isolate,
                    );
                    rt::local!(t = JSFunctionBuilder::construct(isolate, sfi, context));
                    value = Handle::<Object>::from_handle(t.set_feedback_cell(feedback_cell).build());
                }
                // Compute the property attributes. According to ECMA-262,
                // the property must be non-configurable except in eval.
                let script = cast::<Script, HeapObject, _, Tagged<Script>>(closure.shared().script());
                let attr: PropertyAttributes = if script.is_eval() { NONE } else { DONT_DELETE };
                // https://tc39.es/ecma262/#sec-globaldeclarationinstantiation 5.d:
                // If hasRestrictedGlobal is true, throw a syntax_error exception.
                let result = declare_global(isolate, global, name, value, attr, is_var, RedeclarationType::SyntaxError);
                if is_exception_hole_object(result) {
                    return result;
                }
                i = i.wrapping_add(1);
            }
        }
        for_with_handle_limit = for_with_handle_limit.wrapping_add(1024);
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_initialize_disposable_stack(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_initialize_disposable_stack_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_initialize_disposable_stack_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(0, args.length());
    let disposable_stack = isolate.factory().new_js_disposable_stack_base();
    JSDisposableStackBase::initialize_js_disposable_stack_base(isolate, disposable_stack);
    TaggedObject::from_tagged_impl(disposable_stack.deref().base.base)
}

pub unsafe fn add_to_disposable_stack(
    isolate: Ptr<Isolate>,
    stack: DirectHandle<JSDisposableStackBase>,
    value: DirectHandle<JSAny, Handle<JSAny>>,
    type_: DisposeMethodCallType,
    hint: DisposeMethodHint,
) -> Maybe<bool> {
    let mut method = DirectHandle::<Object, Handle<Object>>::new();
    if !JSDisposableStackBase::check_value_and_get_dispose_method(isolate, value, hint).to_direct_handle_ptr(method.p())
    {
        rt::dcheck!(isolate.has_exception());
        return Maybe::<bool>::from_null_maybe_type_bool(NULL_MAYBE);
    }
    // Return the DisposableResource Record { [[ResourceValue]]: V, [[Hint]]:
    // hint, [[dispose_method]]: method }.
    JSDisposableStackBase::add(isolate, stack, DirectHandle::from_direct_handle_js_any(value), method, type_, hint);
    just(true)
}

pub unsafe fn runtime_add_disposable_value(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_add_disposable_value_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_add_disposable_value_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let stack = <DirectHandle<JSDisposableStackBase>>::from_handle(
        args.at::<JSDisposableStackBase, Handle_2<JSDisposableStackBase>>(0),
    );
    let value = DirectHandle::<JSAny, Handle<JSAny>>::from_handle(args.at::<JSAny, Handle<JSAny>>(1));
    // a. If V is either null or undefined and hint is sync-dispose, return
    // unused.
    if !is_null_or_undefined(value.deref().base) {
        maybe_return!(
            add_to_disposable_stack(
                isolate,
                stack,
                value,
                DisposeMethodCallType::ValueIsReceiver,
                DisposeMethodHint::SyncDispose
            ),
            TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base)
        );
    }
    value.deref().base
}

pub unsafe fn runtime_add_async_disposable_value(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_add_async_disposable_value_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_add_async_disposable_value_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let stack = <DirectHandle<JSDisposableStackBase>>::from_handle(
        args.at::<JSDisposableStackBase, Handle_2<JSDisposableStackBase>>(0),
    );
    let value = DirectHandle::<JSAny, Handle<JSAny>>::from_handle(args.at::<JSAny, Handle<JSAny>>(1));
    // CreateDisposableResource
    // 1. If method is not present, then
    //   a. If V is either null or undefined, then
    //     i. Set V to undefined.
    //     ii. Set method to undefined.
    maybe_return!(
        add_to_disposable_stack(
            isolate,
            stack,
            if is_null_or_undefined(value.deref().base) {
                DirectHandle::<JSAny, Handle<JSAny>>::from_handle_undefined(isolate.factory().undefined_value())
            } else {
                value
            },
            DisposeMethodCallType::ValueIsReceiver,
            DisposeMethodHint::AsyncDispose
        ),
        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base)
    );
    value.deref().base
}

pub unsafe fn runtime_dispose_disposable_stack(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_dispose_disposable_stack_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_dispose_disposable_stack_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(5, args.length());
    let disposable_stack = <DirectHandle<JSDisposableStackBase>>::from_handle(
        args.at::<JSDisposableStackBase, Handle_2<JSDisposableStackBase>>(0),
    );
    let continuation_token = DirectHandle::<Smi, Handle<Smi>>::from_handle(args.at::<Smi, Handle<Smi>>(1));
    let continuation_error = args.at::<Object, Handle<Object>>(2);
    let continuation_message = args.at::<Object, Handle<Object>>(3);
    let has_await_using = DirectHandle::<Smi, Handle<Smi>>::from_handle(args.at::<Smi, Handle<Smi>>(4));
    // If state is not Disposed, then the disposing of the resources has
    // not started yet. So, if the continuation token is Rethrow we need
    // to set error and error message on the disposable stack.
    if !matches!(disposable_stack.state(), DisposableStackState::Disposed)
        && continuation_token.deref_smi().eq(Smi::from_int(TryFinallyContinuationToken::RethrowToken as i32).base)
    {
        disposable_stack.set_error(
            TaggedUnion::from_tagged_object(continuation_error.deref_object()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        disposable_stack.set_error_message(
            TaggedUnion::from_tagged_object(continuation_message.deref_object()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }
    // DCHECK_IMPLIES(disposable_stack->state() == DisposableStackState::Disposed,
    //     static_cast<DisposableStackResourcesType>(Smi::to_int(*has_await_using)) ==
    //     DisposableStackResourcesType::AtLeastOneAsync);
    disposable_stack.set_state(DisposableStackState::Disposed);
    let mut result = DirectHandle::<Object, Handle<Object>>::new();
    assign_return_failure_on_exception_5!(
        isolate,
        result.p(),
        JSDisposableStackBase::dispose_resources(
            isolate,
            disposable_stack,
            DisposableStackResourcesType::from_raw(Smi::to_int(TaggedObject::from_tagged_impl(
                has_await_using.deref_smi().base
            )))
        )
    );
    result.deref_object()
}

pub unsafe fn runtime_handle_exceptions_in_dispose_disposable_stack(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_handle_exceptions_in_dispose_disposable_stack_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_handle_exceptions_in_dispose_disposable_stack_impl(
    args: RuntimeArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(3, args.length());
    let disposable_stack = <DirectHandle<JSDisposableStackBase>>::from_handle(
        args.at::<JSDisposableStackBase, Handle_2<JSDisposableStackBase>>(0),
    );
    let exception = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(1));
    let message = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(2));
    if !isolate.is_catchable_by_javascript(exception.deref_object()) {
        return isolate.throw(exception.deref_object(), Ptr::null(), false);
    }
    JSDisposableStackBase::handle_error_in_disposal(isolate, disposable_stack, exception, message);
    TaggedObject::from_tagged_impl(disposable_stack.deref().base.base)
}

pub unsafe fn declare_eval_helper(
    isolate: Ptr<Isolate>,
    name: Handle_2<String>,
    value: Handle<Object>,
) -> TaggedObject {
    // Declarations are always made in a function, native, eval, or script
    // context, or a declaration block scope. Since this is called from eval, the
    // context passed is the context of the caller, which may be some nested
    // context and not the declaration context.
    let context = Handle_2::with_object(isolate.context().declaration_context(), isolate);
    // Regular JS inside a module is always strict, so direct sloppy eval can
    // only reach a ModuleContext via debug-evaluate. Module contexts cannot be
    // extended (their extension slot holds the SourceTextModule), so disallow
    // hoisting var/function declarations into them altogether.
    if context.is_module_context() {
        // DCHECK(HasDebugEvaluateContextInChain(isolate->context(), *context));
        throw_new_error_return_failure!(
            isolate,
            new_eval_error_with_args_string(MessageTemplate::VarNotAllowedInEvalScope, name)
        );
    }
    // DCHECK(context->is_function_context() || IsNativeContext(*context) || context->is_script_context() ||
    //     context->is_eval_context() || (context->is_block_context() &&
    //     context->scope_info()->is_declaration_scope()));
    let is_var = is_undefined_object(value.deref_object());
    rt::dcheck!(!!is_var || is_js_function(value.deref_object()));
    let mut index: i32 = 0;
    let mut attributes: PropertyAttributes = 0;
    let mut init_flag = InitializationFlag::NeedsInitialization;
    let mut mode = VariableMode::Let;
    let holder = DirectHandle::<Object, Handle<Object>>::from_handle(Context::lookup(
        context,
        name,
        ContextLookupFlags::DONT_FOLLOW_CHAINS,
        index.p(),
        attributes.p(),
        init_flag.p(),
        mode.p(),
        Ptr::null(),
    ));
    // DCHECK(holder.is_null() || !is_source_text_module(*holder));
    rt::dcheck!(!isolate.has_exception());
    if attributes != ABSENT && is_js_global_object(holder.deref_object()) {
        // https://tc39.es/ecma262/#sec-evaldeclarationinstantiation 8.a.iv.1.b:
        // If fnDefinable is false, throw a type_error exception.
        return declare_global(
            isolate,
            cast::<JSGlobalObject, Object, _, _>(holder),
            name,
            value,
            NONE,
            is_var,
            RedeclarationType::TypeError,
        );
    }
    if context.has_extension() && is_js_global_object_heap_object(context.extension()) {
        let global = <DirectHandle<JSGlobalObject>>::with_object(
            cast::<JSGlobalObject, HeapObject, _, Tagged<JSGlobalObject>>(context.extension()),
            isolate,
        );
        return declare_global(isolate, global, name, value, NONE, is_var, RedeclarationType::TypeError);
    } else if context.is_script_context() {
        // DCHECK(is_js_global_object(context->global_object()));
        let global = <DirectHandle<JSGlobalObject>>::with_object(
            cast::<JSGlobalObject, JSGlobalObject, _, Tagged<JSGlobalObject>>(context.global_object()),
            isolate,
        );
        return declare_global(isolate, global, name, value, NONE, is_var, RedeclarationType::TypeError);
    }
    let object: DirectHandle<JSObject>;
    if attributes != ABSENT {
        // For regular sloppy eval, conflicts with lexical bindings (and with the
        // implicit `arguments` binding in a non-simple parameter scope) are caught
        // at parse time by DeclarationScope::CheckConflictingVarDeclarations.
        // During debug-evaluate, deserializing a DebugEvaluateContext creates a
        // DeclarationScope that stops that check before reaching enclosing
        // contexts, so we can encounter lexical/read-only bindings here.
        if is_lexical_variable_mode(mode)
            || (attributes & READ_ONLY) != 0
            || (index != Context::NOT_FOUND
                && context.is_function_context()
                && !context.scope_info().has_simple_parameters())
        {
            // DCHECK(HasDebugEvaluateContextInChain(isolate->context(), *context));
            return throw_redeclaration_error(isolate, name, RedeclarationType::SyntaxError);
        }
        rt::dcheck!(NONE == attributes);
        rt::dcheck!(matches!(mode, VariableMode::Var));
        rt::dcheck!(matches!(init_flag, InitializationFlag::CreatedInitialized));
        // Skip var re-declarations.
        if is_var {
            return TaggedObject::from_tagged_impl(
                ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base,
            );
        }
        if index != Context::NOT_FOUND {
            // DCHECK(holder.is_identical_to(context));
            // DCHECK(!context->is_element_tdz_hole(index));
            Context::set_context(DirectHandle::from_handle(context), index, DirectHandle::from_handle(value), isolate);
            let scope_info = context.scope_info();
            let var_index = index.wrapping_sub(scope_info.context_header_length());
            if matches!(scope_info.context_local_maybe_assigned_flag(var_index), MaybeAssignedFlag::NotAssigned) {
                // Debug-evaluate can overwrite a context slot that was statically
                // marked NotAssigned when the enclosing scope was parsed.
                isolate.mark_context_slot_not_assigned_is_unreliable();
            }
            return TaggedObject::from_tagged_impl(
                ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base,
            );
        }
        object = cast::<JSObject, Object, _, DirectHandle<JSObject>>(holder);
    // DCHECK(is_js_context_extension_object(*object));
    } else if context.has_extension() {
        object = direct_handle_tagged::<JSObject, _, Handle_2<JSObject>>(context.extension_object(), isolate);
    // DCHECK(is_js_context_extension_object(*object));
    } else if context.scope_info().has_context_extension_slot() {
        // Sloppy varblock and function contexts might not have an extension object
        // yet. Sloppy eval will never have an extension object, as vars are hoisted
        // out, and lets are known statically.
        // DCHECK((context->is_block_context() && context->scope_info()->is_declaration_scope()) ||
        //     context->is_function_context());
        // DCHECK(context->scope_info()->sloppy_eval_can_extend_vars());
        object = <DirectHandle<JSObject>>::from_handle(isolate.factory().new_js_object(
            DirectHandle::from_handle(isolate.context_extension_function()),
            AllocationType::Young,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        context.set_extension(object.deref().base, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        let scope_info = context.scope_info();
        if !scope_info.some_context_has_extension() {
            scope_info.mark_some_context_has_extension();
            DependentCode::deoptimize_dependency_groups_tagged_scope_info(
                isolate,
                scope_info,
                Flags::from_flag(DependentCode::EMPTY_CONTEXT_EXTENSION_GROUP),
            );
        }
    } else {
        throw_new_error_return_failure!(
            isolate,
            new_eval_error_with_args_string(MessageTemplate::VarNotAllowedInEvalScope, name)
        );
    }
    if JSObject::set_own_property_ignore_attributes(
        object,
        DirectHandle::from_handle_string(name),
        DirectHandle::from_handle(value),
        NONE,
    )
    .is_empty()
    {
        rt::dcheck!(isolate.has_exception());
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_declare_eval_function(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_declare_eval_function_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_declare_eval_function_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let name = args.at::<String, Handle_2<String>>(0);
    let value = args.at::<Object, Handle<Object>>(1);
    declare_eval_helper(isolate, name, value)
}

pub unsafe fn runtime_declare_eval_var(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_declare_eval_var_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_declare_eval_var_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let name = args.at::<String, Handle_2<String>>(0);
    declare_eval_helper(isolate, name, Handle::from_handle(isolate.factory().undefined_value()))
}

/// Find the arguments of the JavaScript function invocation that called
/// into C++ code. Collect these in a newly allocated array of handles.
pub unsafe fn get_caller_arguments(ret: Ptr<DirectHandleVector<Object, Handle<Object>>>, isolate: Ptr<Isolate>) {
    // Find frame containing arguments passed to the caller.
    rt::local!(it = JavaScriptStackFrameIterator::construct(isolate));
    let frame = it.frame();
    rt::scoped!(VectorSharedFunctionInfoTagged, functions = VectorSharedFunctionInfoTagged::new());
    frame.dyn_get_functions(functions.p());
    if functions.size() > 1 {
        let inlined_jsframe_index = (functions.size() as i32).wrapping_sub(1);
        rt::object!(translated_values = TranslatedState::construct_with_frame(frame));
        translated_values.prepare(frame.fp());
        let mut argument_count: i32 = 0;
        let translated_frame =
            translated_values.get_arguments_info_from_js_frame_index(inlined_jsframe_index, argument_count.p());
        let iter = translated_frame.begin();
        // Skip the function.
        iter.post_inc(0);
        // Skip the receiver.
        iter.post_inc(0);
        argument_count = argument_count.wrapping_sub(1);
        *ret.m() = DirectHandleVector::new_isolate(isolate, argument_count as usize);
        let _param_data = rt::guard(ret);
        let mut should_deoptimize = false;
        let mut i: i32 = 0;
        while i < argument_count {
            // If we materialize any object, we should deoptimize the frame because we
            // might alias an object that was eliminated by escape analysis.
            should_deoptimize = should_deoptimize || iter.arrow_mut().is_materialized_object();
            let value = DirectHandle::<Object, Handle<Object>>::from_handle(iter.arrow_mut().get_value());
            *ret.index_mut(i as usize).m() = value;
            iter.post_inc(0);
            i += 1;
        }
        if should_deoptimize {
            translated_values.store_materialized_values_and_deopt(frame);
        }
        core::mem::forget(_param_data);
    } else {
        let args_count = frame.get_actual_argument_count();
        *ret.m() = DirectHandleVector::new_isolate(isolate, args_count as usize);
        let _param_data = rt::guard(ret);
        for i in 0..args_count {
            let val =
                DirectHandle::<Object, Handle<Object>>::with_object_object(frame.get_parameter(i as i32), isolate);
            *ret.index_mut(i as usize).m() = val;
        }
        core::mem::forget(_param_data);
    }
}

pub unsafe fn new_sloppy_arguments(
    isolate: Ptr<Isolate>,
    callee: DirectHandle<JSFunction>,
    parameters: HandleArguments,
    argument_count: u32,
) -> DirectHandle<JSObject> {
    check!(!is_derived_constructor(callee.shared().kind()), c"!IsDerivedConstructor(callee->shared()->kind())");
    check!(callee.shared().has_simple_parameters(), c"callee->shared()->has_simple_parameters()");
    let result = <DirectHandle<JSObject>>::from_handle(
        isolate.factory().new_sloppy_arguments_object(callee, argument_count as i32),
    );
    // Allocate the elements if needed.
    let parameter_count = callee.shared().internal_formal_parameter_count_without_receiver() as u32;
    if argument_count > 0 {
        if parameter_count > 0 {
            let mapped_count = argument_count.min(parameter_count);
            // Store the context and the arguments array at the beginning of the
            // parameter map.
            let context = <DirectHandle<Context>>::with_object(isolate.context(), isolate);
            let arguments = <DirectHandle<FixedArray>>::from_handle(isolate.factory().new_fixed_array(
                argument_count,
                AllocationType::Young,
                AllocationHint::new(),
            ));
            let parameter_map = isolate.factory().new_sloppy_arguments_elements::<Isolate>(
                mapped_count,
                context,
                arguments,
                AllocationType::Young,
            );
            let aliased_map = isolate.native_context().fast_aliased_arguments_map();
            check_eq!(
                aliased_map.instance_size(),
                result.map().instance_size(),
                c"aliased_map->instance_size() == result->map()->instance_size()"
            );
            result.set_map(isolate, aliased_map);
            result.set_elements(Tagged::from_tagged(parameter_map.deref()), WriteBarrierMode::UPDATE_WRITE_BARRIER);
            // Loop over the actual parameters backwards.
            let mut index = argument_count.wrapping_sub(1);
            while index >= mapped_count {
                // These go directly in the arguments array and have no
                // corresponding slot in the parameter map.
                arguments.set_value(index, parameters.index(index as i32), DEFAULT_MODE);
                index = index.wrapping_sub(1);
            }
            let scope_info = <DirectHandle<ScopeInfo>>::with_object(callee.shared().scope_info(), isolate);
            // First mark all mappable slots as unmapped and copy the values into the
            // arguments object.
            for i in 0..mapped_count {
                arguments.set_value(i, parameters.index(i as i32), DEFAULT_MODE);
                parameter_map
                    .set_mapped_entries(i, TaggedUnion::from_tagged(isolate.factory().the_hole_value().deref()));
            }
            // Walk all context slots to find context allocated parameters. Mark each
            // found parameter as mapped.
            let roots = ReadOnlyRoots::from_isolate(isolate);
            let mut i: i32 = 0;
            while i < scope_info.context_local_count() {
                'next: {
                    if !scope_info.context_local_is_parameter(i) {
                        break 'next;
                    }
                    let parameter = scope_info.context_local_parameter_number(i);
                    if parameter >= mapped_count {
                        break 'next;
                    }
                    arguments.set_the_hole_read_only_roots(roots, parameter);
                    let slot = Smi::from_int(scope_info.context_header_length().wrapping_add(i));
                    parameter_map.set_mapped_entries(parameter, TaggedUnion::from_tagged_smi(slot));
                }
                i += 1;
            }
        } else {
            // If there is no aliasing, the arguments object elements are not
            // special in any way.
            let elements = <DirectHandle<FixedArray>>::from_handle(isolate.factory().new_fixed_array(
                argument_count,
                AllocationType::Young,
                AllocationHint::new(),
            ));
            result.set_elements(Tagged::from_tagged(elements.deref()), WriteBarrierMode::UPDATE_WRITE_BARRIER);
            for i in 0..argument_count {
                elements.set_value(i, parameters.index(i as i32), DEFAULT_MODE);
            }
        }
    }
    result
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HandleArguments {
    pub array: Vector<DirectHandle<Object, Handle<Object>>>,
}

impl HandleArguments {
    /// If direct handles are enabled, it is the responsibility of the caller to
    /// ensure that the memory pointed to by `array` is scanned during CSS, e.g.,
    /// it comes from a `DirectHandleVector<Object>`.
    #[inline]
    pub unsafe fn new(array: Vector<DirectHandle<Object, Handle<Object>>>) -> Self { Self { array } }

    #[inline]
    pub unsafe fn index(&self, index: i32) -> TaggedObject { (*self.array.index(index as usize)).deref_object() }
}

pub unsafe fn runtime_new_sloppy_arguments(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_new_sloppy_arguments_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_new_sloppy_arguments_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let callee = <DirectHandle<JSFunction>>::from_handle(args.at::<JSFunction, Handle_2<JSFunction>>(0));
    // This generic runtime function can also be used when the caller has been
    // inlined, we use the slow but accurate {get_caller_arguments}.
    rt::object!(DirectHandleVector<Object, Handle<Object>>, arguments = get_caller_arguments(isolate));
    let argument_getter = HandleArguments::new(Vector::with_data(arguments.data_mut(), arguments.size()));
    TaggedObject::from_tagged_impl(
        new_sloppy_arguments(isolate, callee, argument_getter, arguments.size() as u32).deref().base.base,
    )
}

pub unsafe fn runtime_new_strict_arguments(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_new_strict_arguments_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_new_strict_arguments_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let callee = <DirectHandle<JSFunction>>::from_handle(args.at::<JSFunction, Handle_2<JSFunction>>(0));
    // This generic runtime function can also be used when the caller has been
    // inlined, we use the slow but accurate {get_caller_arguments}.
    rt::object!(DirectHandleVector<Object, Handle<Object>>, arguments = get_caller_arguments(isolate));
    let argument_count = arguments.size() as i32;
    let result = <DirectHandle<JSObject>>::from_handle(isolate.factory().new_arguments_object(callee, argument_count));
    if argument_count != 0 {
        let array = <DirectHandle<FixedArray>>::from_handle(isolate.factory().new_fixed_array(
            argument_count as u32,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        let no_gc = DisallowGarbageCollection::new();
        rt::object!(WriteBarrierModeScope, mut mode = array.get_write_barrier_mode(no_gc));
        for i in 0..argument_count {
            array.set_value(i as u32, (*arguments.index_mut(i as usize)).deref_object(), mode.deref());
        }
        result.set_elements(Tagged::from_tagged(array.deref()), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

pub unsafe fn runtime_new_rest_parameter(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_new_rest_parameter_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_new_rest_parameter_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let callee = <DirectHandle<JSFunction>>::from_handle(args.at::<JSFunction, Handle_2<JSFunction>>(0));
    let start_index = callee.shared().internal_formal_parameter_count_without_receiver() as i32;
    // This generic runtime function can also be used when the caller has been
    // inlined, we use the slow but accurate {get_caller_arguments}.
    rt::object!(DirectHandleVector<Object, Handle<Object>>, arguments = get_caller_arguments(isolate));
    let argument_count = arguments.size() as i32;
    let num_elements = argument_count.wrapping_sub(start_index).max(0);
    let result = <DirectHandle<JSObject>>::from_handle_js_array(isolate.factory().new_js_array_elements_kind(
        ElementsKind::PACKED_ELEMENTS,
        num_elements as u32,
        num_elements as u32,
        ArrayStorageAllocationMode::DONT_INITIALIZE_ARRAY_ELEMENTS,
        AllocationType::Young,
    ));
    if num_elements == 0 {
        return TaggedObject::from_tagged_impl(result.deref().base.base);
    }
    {
        let no_gc = DisallowGarbageCollection::new();
        let elements = cast::<FixedArray, FixedArrayBase, _, Tagged<FixedArray>>(result.elements());
        rt::object!(WriteBarrierModeScope, mut mode = elements.get_write_barrier_mode(no_gc));
        for i in 0..num_elements {
            elements.set_value(
                i as u32,
                (*arguments.index_mut(i.wrapping_add(start_index) as usize)).deref_object(),
                mode.deref(),
            );
        }
    }
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

pub unsafe fn runtime_new_closure(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_new_closure_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_new_closure_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let shared =
        <DirectHandle<SharedFunctionInfo>>::from_handle(args.at::<SharedFunctionInfo, Handle_2<SharedFunctionInfo>>(0));
    let feedback_cell = <DirectHandle<FeedbackCell>>::from_handle(args.at::<FeedbackCell, Handle_2<FeedbackCell>>(1));
    let context = <DirectHandle<Context>>::with_object(isolate.context(), isolate);
    rt::local!(t = JSFunctionBuilder::construct(isolate, shared, context));
    TaggedObject::from_tagged_impl(
        t.set_feedback_cell(feedback_cell).set_allocation_type(AllocationType::Young).build().deref().base.base,
    )
}

pub unsafe fn runtime_new_function_context(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_new_function_context_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_new_function_context_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let scope_info = <DirectHandle<ScopeInfo>>::from_handle(args.at::<ScopeInfo, Handle_2<ScopeInfo>>(0));
    let outer = <DirectHandle<Context>>::with_object(isolate.context(), isolate);
    TaggedObject::from_tagged_impl(isolate.factory().new_function_context(outer, scope_info).deref().base.base)
}

/// TODO(jgruber): Rename these functions to 'New...Context'.
pub unsafe fn runtime_push_with_context(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    // TODO(jgruber): Rename these functions to 'New...Context'.
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_push_with_context_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_push_with_context_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let extension_object = <DirectHandle<JSReceiver>>::from_handle(args.at::<JSReceiver, Handle_2<JSReceiver>>(0));
    let scope_info = <DirectHandle<ScopeInfo>>::from_handle(args.at::<ScopeInfo, Handle_2<ScopeInfo>>(1));
    let current = <DirectHandle<Context>>::with_object(isolate.context(), isolate);
    TaggedObject::from_tagged_impl(
        isolate.factory().new_with_context(current, scope_info, extension_object).deref().base.base,
    )
}

/// TODO(jgruber): Rename these functions to 'New...Context'.
pub unsafe fn runtime_push_catch_context(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    // TODO(jgruber): Rename these functions to 'New...Context'.
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_push_catch_context_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_push_catch_context_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let thrown_object = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(0));
    let scope_info = <DirectHandle<ScopeInfo>>::from_handle(args.at::<ScopeInfo, Handle_2<ScopeInfo>>(1));
    let current = <DirectHandle<Context>>::with_object(isolate.context(), isolate);
    TaggedObject::from_tagged_impl(
        isolate.factory().new_catch_context(current, scope_info, thrown_object).deref().base.base,
    )
}

/// TODO(jgruber): Rename these functions to 'New...Context'.
pub unsafe fn runtime_push_block_context(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    // TODO(jgruber): Rename these functions to 'New...Context'.
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_push_block_context_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_push_block_context_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let scope_info = <DirectHandle<ScopeInfo>>::from_handle(args.at::<ScopeInfo, Handle_2<ScopeInfo>>(0));
    let current = <DirectHandle<Context>>::with_object(isolate.context(), isolate);
    TaggedObject::from_tagged_impl(isolate.factory().new_block_context(current, scope_info).deref().base.base)
}

pub unsafe fn runtime_delete_lookup_slot(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_delete_lookup_slot_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_delete_lookup_slot_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let name = args.at::<String, Handle_2<String>>(0);
    let mut index: i32 = 0;
    let mut attributes: PropertyAttributes = 0;
    let mut flag = InitializationFlag::NeedsInitialization;
    let mut mode = VariableMode::Let;
    let context = Handle_2::with_object(isolate.context(), isolate);
    let holder = DirectHandle::<Object, Handle<Object>>::from_handle(Context::lookup(
        context,
        name,
        ContextLookupFlags::FOLLOW_CHAINS,
        index.p(),
        attributes.p(),
        flag.p(),
        mode.p(),
        Ptr::null(),
    ));
    // If the slot was not found the result is true.
    if holder.is_null() {
        // In case of JSProxy, an exception might have been thrown.
        if isolate.has_exception() {
            return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
        }
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).true_value().base.base.base);
    }
    // If the slot was found in a context or in module imports and exports it
    // should be DONT_DELETE.
    if is_context(holder.deref_object()) || is_source_text_module(holder.deref_object()) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).false_value().base.base.base);
    }
    // The slot was found in a JSReceiver, either a context extension object,
    // the global object, or the subject of a with.  Try to delete it
    // (respecting DONT_DELETE).
    let object = cast::<JSReceiver, Object, _, DirectHandle<JSReceiver>>(holder);
    let result = JSReceiver::delete_property_isolate(
        isolate,
        object,
        DirectHandle::from_handle_string(name),
        LanguageMode::Sloppy,
    );
    maybe_return!(
        result,
        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base)
    );
    TaggedObject::from_tagged_impl(
        ReadOnlyRoots::from_isolate(isolate).boolean_value(result.from_just()).base.base.base,
    )
}

pub unsafe fn load_lookup_slot(
    isolate: Ptr<Isolate>,
    name: Handle_2<String>,
    should_throw: ShouldThrow,
    receiver_return: Ptr<Handle<Object>>,
) -> MaybeDirectHandle<Object> {
    let mut index: i32 = 0;
    let mut attributes: PropertyAttributes = 0;
    let mut flag = InitializationFlag::NeedsInitialization;
    let mut mode = VariableMode::Let;
    let context = Handle_2::with_object(isolate.context(), isolate);
    let holder = Context::lookup(
        context,
        name,
        ContextLookupFlags::FOLLOW_CHAINS,
        index.p(),
        attributes.p(),
        flag.p(),
        mode.p(),
        Ptr::null(),
    );
    if isolate.has_exception() {
        return MaybeDirectHandle::new();
    }
    if !holder.is_null() && is_source_text_module(holder.deref_object()) {
        let receiver = Handle::<Object>::from_handle(isolate.factory().undefined_value());
        let mut value = SourceTextModule::load_variable(
            isolate,
            DirectHandle::from_handle(cast::<SourceTextModule, Object, _, Handle_2<SourceTextModule>>(holder)),
            index,
        );
        // Check for uninitialized bindings. This looks at the value rather than
        // at {flag}, so that it also covers imports, whose cell belongs to the
        // exporting module. The hole must never escape as a value.
        if is_tdz_hole_object(value.deref_object()) {
            throw_new_error!(isolate, new_reference_error_with_args_string_handle(MessageTemplate::NotDefined, name));
        }
        if !receiver_return.is_null() {
            *receiver_return.m() = receiver;
        }
        return MaybeDirectHandle::from_handle::<Object, _>(value);
    }
    if index != Context::NOT_FOUND {
        rt::dcheck!(is_context(holder.deref_object()));
        let holder_context =
            <DirectHandle<Context>>::from_handle(cast::<Context, Object, _, Handle_2<Context>>(holder));
        // If the "property" we were looking for is a local variable, the
        // receiver is the global object; see ECMA-262, 3rd., 10.1.6 and 10.2.3.
        let receiver = Handle::<Object>::from_handle(isolate.factory().undefined_value());
        // Check for uninitialized bindings.
        if matches!(flag, InitializationFlag::NeedsInitialization) && holder_context.is_element_tdz_hole(index) {
            throw_new_error!(isolate, new_reference_error_with_args_string_handle(MessageTemplate::NotDefined, name));
        }
        if !receiver_return.is_null() {
            *receiver_return.m() = receiver;
        }
        let mut value = Context::get_context(holder_context, index, isolate);
        rt::dcheck!(!is_tdz_hole_object(value.deref_object()));
        return MaybeDirectHandle::from_direct_handle_2(value);
    }
    // Otherwise, if the slot was found the holder is a context extension
    // object, subject of a with, or a global object.  We read the named
    // property from it.
    if !holder.is_null() {
        // No need to unhole the value here.  This is taken care of by the
        // GetProperty function.
        let mut value = DirectHandle::<Object, Handle<Object>>::new();
        assign_return_on_exception_2!(
            value.p(),
            Object::get_property_isolate(
                isolate,
                DirectHandle::from_handle(cast::<JSAny, Object, _, Handle<JSAny>>(holder)),
                DirectHandle::from_handle_string(name)
            )
        );
        if !receiver_return.is_null() {
            *receiver_return.m() = if is_js_global_object(holder.deref_object())
                || is_js_context_extension_object(holder.deref_object())
            {
                cast::<Object, Undefined, _, Handle<Object>>(isolate.factory().undefined_value())
            } else {
                holder
            };
        }
        return MaybeDirectHandle::from_direct_handle_2(value);
    }
    if matches!(should_throw, ShouldThrow::ThrowOnError) {
        // The property doesn't exist - throw exception.
        throw_new_error!(isolate, new_reference_error_with_args_string_handle(MessageTemplate::NotDefined, name));
    }
    // The property doesn't exist - return undefined.
    if !receiver_return.is_null() {
        *receiver_return.m() = Handle::from_handle(isolate.factory().undefined_value());
    }
    MaybeDirectHandle::from_handle::<Undefined, _>(isolate.factory().undefined_value())
}

pub unsafe fn runtime_load_lookup_slot(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_load_lookup_slot_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_load_lookup_slot_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let name = args.at::<String, Handle_2<String>>(0);
    return_result_or_failure!(isolate, load_lookup_slot(isolate, name, ShouldThrow::ThrowOnError, Ptr::null()));
}

pub unsafe fn runtime_load_lookup_slot_inside_typeof(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_load_lookup_slot_inside_typeof_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_load_lookup_slot_inside_typeof_impl(
    args: RuntimeArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let name = args.at::<String, Handle_2<String>>(0);
    return_result_or_failure!(isolate, load_lookup_slot(isolate, name, ShouldThrow::DontThrow, Ptr::null()));
}

pub unsafe fn runtime_load_lookup_slot_for_call(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> ObjectPair {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_load_lookup_slot_for_call_impl(args, isolate)
}

#[inline(always)]
pub unsafe fn runtime_load_lookup_slot_for_call_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> ObjectPair {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let name = args.at::<String, Handle_2<String>>(0);
    let mut value = DirectHandle::<Object, Handle<Object>>::new();
    let mut receiver = Handle::<Object>::new();
    if !load_lookup_slot(isolate, name, ShouldThrow::ThrowOnError, receiver.p()).to_direct_handle_ptr(value.p()) {
        rt::dcheck!(isolate.has_exception());
        return make_pair(
            TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base),
            TaggedObject::new(),
        );
    }
    make_pair(value.deref_object(), receiver.deref_object())
}

pub unsafe fn runtime_load_lookup_slot_for_call_baseline(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_load_lookup_slot_for_call_baseline_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_load_lookup_slot_for_call_baseline_impl(
    args: RuntimeArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let name = args.at::<String, Handle_2<String>>(0);
    // Output pair is returned into two consecutive stack slots.
    let value_ret = args.slot_from_address_at(1, 0);
    let receiver_ret = args.slot_from_address_at(1, -1);
    let mut receiver = Handle::<Object>::new();
    let mut value = DirectHandle::<Object, Handle<Object>>::new();
    if !load_lookup_slot(isolate, name, ShouldThrow::ThrowOnError, receiver.p()).to_handle_direct_handle_ptr(value.p())
    {
        rt::dcheck!(isolate.has_exception());
        value_ret
            .store(TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base));
        receiver_ret.store(TaggedObject::new());
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    value_ret.store(value.deref_object());
    receiver_ret.store(receiver.deref_object());
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn store_lookup_slot(
    isolate: Ptr<Isolate>,
    context: Handle_2<Context>,
    name: Handle_2<String>,
    mut value: DirectHandle<Object, Handle<Object>>,
    language_mode: LanguageMode,
    context_lookup_flags: ContextLookupFlags,
) -> MaybeDirectHandle<Object> {
    let mut index: i32 = 0;
    let mut attributes: PropertyAttributes = 0;
    let mut flag = InitializationFlag::NeedsInitialization;
    let mut mode = VariableMode::Let;
    let mut is_sloppy_function_name = false;
    let holder = Context::lookup(
        context,
        name,
        context_lookup_flags,
        index.p(),
        attributes.p(),
        flag.p(),
        mode.p(),
        is_sloppy_function_name.p(),
    );
    if holder.is_null() {
        // In case of JSProxy, an exception might have been thrown.
        if isolate.has_exception() {
            return MaybeDirectHandle::new();
        }
    } else if is_source_text_module(holder.deref_object()) {
        let module = <DirectHandle<SourceTextModule>>::from_handle(cast::<
            SourceTextModule,
            Object,
            _,
            Handle_2<SourceTextModule>,
        >(holder));
        // Check for uninitialized bindings, see load_lookup_slot.
        if is_tdz_hole_object(SourceTextModule::load_variable(isolate, module, index).deref_object()) {
            throw_new_error!(isolate, new_reference_error_with_args_string_handle(MessageTemplate::NotDefined, name));
        }
        if (attributes & READ_ONLY) == 0 {
            SourceTextModule::store_variable(module, index, value);
        } else {
            throw_new_error!(isolate, new_type_error(MessageTemplate::ConstAssign));
        }
        return MaybeDirectHandle::from_direct_handle_2(value);
    }
    // The property was found in a context slot.
    if index != Context::NOT_FOUND {
        let holder_context = cast::<Context, Object, _, Handle_2<Context>>(holder);
        if matches!(flag, InitializationFlag::NeedsInitialization) && holder_context.is_element_tdz_hole(index) {
            throw_new_error!(isolate, new_reference_error_with_args_string_handle(MessageTemplate::NotDefined, name));
        }
        if (attributes & READ_ONLY) == 0 {
            Context::set_context(DirectHandle::from_handle(holder_context), index, value, isolate);
            let scope_info = holder_context.scope_info();
            let var_index = index.wrapping_sub(scope_info.context_header_length());
            if matches!(scope_info.context_local_maybe_assigned_flag(var_index), MaybeAssignedFlag::NotAssigned) {
                // Debug-evaluate can overwrite a context slot that was statically
                // marked NotAssigned when the enclosing scope was parsed.
                isolate.mark_context_slot_not_assigned_is_unreliable();
            }
        } else if !is_sloppy_function_name || is_strict(language_mode) {
            throw_new_error!(isolate, new_type_error(MessageTemplate::ConstAssign));
        }
        return MaybeDirectHandle::from_direct_handle_2(value);
    }
    // Slow case: The property is not in a context slot.  It is either in a
    // context extension object, a property of the subject of a with, or a
    // property of the global object.
    let object: DirectHandle<JSReceiver> = if attributes != ABSENT {
        // The property exists on the holder.
        <DirectHandle<JSReceiver>>::from_handle(cast::<JSReceiver, Object, _, Handle_2<JSReceiver>>(holder))
    } else if is_strict(language_mode) {
        // If absent in strict mode: throw.
        isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate
                    .factory()
                    .new_reference_error_with_args_string_handle(MessageTemplate::NotDefined, name)
                    .deref()
                    .base
                    .base,
            ),
            Ptr::null(),
            false,
        );
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    } else {
        // If absent in sloppy mode: add the property to the global object.
        <DirectHandle<JSReceiver>>::from_direct_handle_js_global_object(direct_handle_tagged(
            context.global_object(),
            isolate,
        ))
    };
    assign_return_on_exception_2!(
        value.p(),
        Object::set_property_isolate(
            isolate,
            DirectHandle::from_direct_handle_js_receiver(object),
            DirectHandle::from_handle_string(name),
            value,
            StoreOrigin::MaybeKeyed,
            nothing::<ShouldThrow>()
        )
    );
    MaybeDirectHandle::from_direct_handle_2(value)
}

pub unsafe fn runtime_store_lookup_slot_sloppy(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_store_lookup_slot_sloppy_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_store_lookup_slot_sloppy_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let name = args.at::<String, Handle_2<String>>(0);
    let value = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(1));
    let context = Handle_2::with_object(isolate.context(), isolate);
    return_result_or_failure!(
        isolate,
        store_lookup_slot(isolate, context, name, value, LanguageMode::Sloppy, ContextLookupFlags::FOLLOW_CHAINS)
    );
}

pub unsafe fn runtime_store_lookup_slot_strict(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_store_lookup_slot_strict_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_store_lookup_slot_strict_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let name = args.at::<String, Handle_2<String>>(0);
    let value = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(1));
    let context = Handle_2::with_object(isolate.context(), isolate);
    return_result_or_failure!(
        isolate,
        store_lookup_slot(isolate, context, name, value, LanguageMode::Strict, ContextLookupFlags::FOLLOW_CHAINS)
    );
}

/// Store into a dynamic declaration context for sloppy-mode block-scoped
/// function hoisting which leaks out of an eval.
pub unsafe fn runtime_store_lookup_slot_sloppy_hoisting(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    // Store into a dynamic declaration context for sloppy-mode block-scoped
    // function hoisting which leaks out of an eval.
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_store_lookup_slot_sloppy_hoisting_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_store_lookup_slot_sloppy_hoisting_impl(
    args: RuntimeArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let name = args.at::<String, Handle_2<String>>(0);
    let value = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(1));
    let lookup_flags = ContextLookupFlags::DONT_FOLLOW_CHAINS;
    let declaration_context = Handle_2::with_object(isolate.context().declaration_context(), isolate);
    return_result_or_failure!(
        isolate,
        store_lookup_slot(isolate, declaration_context, name, value, LanguageMode::Sloppy, lookup_flags)
    );
}

pub unsafe fn runtime_store_global_no_hole_check_for_repl_let_or_const(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_store_global_no_hole_check_for_repl_let_or_const_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_store_global_no_hole_check_for_repl_let_or_const_impl(
    args: RuntimeArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let name = <DirectHandle<String>>::from_handle(args.at::<String, Handle_2<String>>(0));
    let value = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(1));
    let native_context = <DirectHandle<Context>>::from_handle_native_context(isolate.native_context());
    let script_contexts =
        <DirectHandle<ScriptContextTable>>::with_object(native_context.script_context_table(), isolate);
    let mut lookup_result = rt::room!(VariableLookupResult);
    let found = script_contexts.lookup(name, lookup_result.p());
    check!(found, c"found");
    let script_context =
        <DirectHandle<Context>>::with_object(script_contexts.get(lookup_result.context_index), isolate);
    if matches!(lookup_result.mode, VariableMode::Const) {
        script_context.set_no_cell(
            lookup_result.slot_index,
            value.deref_object(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    } else {
        Context::set_context(script_context, lookup_result.slot_index, value, isolate);
    }
    value.deref_object()
}
