// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-scopes.cc

use crate::include::v8_maybe::{Just_bool_148, Maybe_PropertyAttributes, Maybe_bool, Nothing_ShouldThrow, kNullMaybe};
use crate::include::v8_source_location::SourceLocation;
use crate::src::base::logging::{CmpEQImpl_i32_i32, V8_Fatal};
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::base::vector::Vector_const_DirectHandle_Object;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{
    AllocationHint, InitializationFlag, IsLexicalVariableMode, LanguageMode, ShouldThrow, VariableMode,
    allocation_type, is_strict, kDontThrow, kNeedsInitialization, kNotAssigned, kThrowOnError, language_mode,
    new_js_object_type, store_origin, variable_mode,
};
use crate::src::common::message_template::message_template;
use crate::src::copies::base::flags::Flags_DependencyGroup_u32;
use crate::src::copies::lib::__vector::vector::vector_Tagged_SharedFunctionInfo;
use crate::src::deoptimizer::translated_state::{
    TranslatedFrame, TranslatedFrame_iterator, TranslatedState, TranslatedValue,
};
use crate::src::execution::arguments::RuntimeArguments;
use crate::src::execution::frames::{
    CommonFrameWithJSLinkage, JavaScriptFrame, JavaScriptFrame_vtable, JavaScriptStackFrameIterator, StackFrame,
};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{
    DirectHandleVector_Object, DirectHandle_ClosureFeedbackCellArray, DirectHandle_Context, DirectHandle_FeedbackCell,
    DirectHandle_FixedArray, DirectHandle_JSAny, DirectHandle_JSDisposableStackBase, DirectHandle_JSFunction,
    DirectHandle_JSGlobalObject, DirectHandle_JSObject, DirectHandle_JSReceiver, DirectHandle_Name,
    DirectHandle_Object, DirectHandle_ScopeInfo, DirectHandle_ScriptContextTable, DirectHandle_SharedFunctionInfo,
    DirectHandle_Smi, DirectHandle_SourceTextModule, DirectHandle_String_, HandleScope, Handle_Context, Handle_Object,
    Handle_String_, direct_handle_JSGlobalObject, direct_handle_JSObject, handle_String_,
};
use crate::src::handles::maybe_handles::MaybeDirectHandle_Object;
use crate::src::heap::factory::{Factory, Factory_JSFunctionBuilder, array_storage_allocation_mode};
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::heap::heap_write_barrier::WriteBarrierModeScope;
use crate::src::interpreter::bytecode_flags_and_tokens::try_finally_continuation_token;
use crate::src::objects::arguments::SloppyArgumentsElements;
use crate::src::objects::casting::{
    Cast_Cell_Object_Tagged, Cast_Context_Object_Handle, Cast_FixedArray_FixedArrayBase_Tagged,
    Cast_JSAny_Object_Handle, Cast_JSGlobalObject_54d4, Cast_JSGlobalObject_7838,
    Cast_JSGlobalObject_HeapObject_Tagged, Cast_JSObject_Object_DirectHandle, Cast_JSReceiver_Object_DirectHandle,
    Cast_JSReceiver_Object_Handle, Cast_Object_Undefined_Handle, Cast_Script_HeapObject_Tagged,
    Cast_SharedFunctionInfo_Object_Handle, Cast_SharedFunctionInfo_Object_Tagged, Cast_SourceTextModule_4c08,
    Cast_SourceTextModule_Object_Handle, Cast_String__Object_Handle,
};
use crate::src::objects::cell::Cell;
use crate::src::objects::contexts::{Context, ContextLookupFlags, DONT_FOLLOW_CHAINS, FOLLOW_CHAINS, ScriptContextTable};
use crate::src::objects::dependent_code::DependentCode;
use crate::src::objects::elements_kind::PACKED_ELEMENTS;
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase_FixedArray_Object, TaggedArrayBase_ebc1};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::function_kind::IsDerivedConstructor;
use crate::src::objects::heap_object::{
    HeapObject, IsContext, IsJSContextExtensionObject, IsJSGlobalObject, IsJSGlobalObject_Tagged_HeapObject,
    IsSourceTextModule, IsString,
};
use crate::src::objects::js_disposable_stack::{
    DisposeMethodCallType, DisposeMethodHint, JSDisposableStackBase, disposable_stack_state, dispose_method_call_type,
    dispose_method_hint,
};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSGlobalObject, JSObject, JSReceiver};
use crate::src::objects::lookup::{LookupIterator, LookupIterator_Configuration};
use crate::src::objects::map::Map;
use crate::src::objects::object_predicates::IsSmi_Tagged_Object;
use crate::src::objects::objects::{Object, UPDATE_WRITE_BARRIER, enforce_define_semantics};
use crate::src::objects::oddball_predicates::{IsExceptionHole, IsNullOrUndefined, IsTdzHole, IsUndefined};
use crate::src::objects::property_details::{ABSENT, DONT_DELETE, DONT_ENUM, NONE, PropertyAttributes, READ_ONLY};
use crate::src::objects::scope_info::{ScopeInfo, VariableLookupResult};
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::source_text_module::SourceTextModule;
use crate::src::objects::tagged::{Tagged_FixedArrayBase, Tagged_Object, Tagged_Union_Object_Hole, Tagged_Union_Smi_Hole};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::runtime::runtime_utils::{MakePair, ObjectPair};

pub unsafe fn Runtime_ThrowConstAssignError(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_ThrowConstAssignError(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ThrowConstAssignError(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let isolate__ = isolate;
    Isolate::Throw(
        isolate__,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewTypeError(Isolate::factory(isolate__), message_template::kConstAssign).op_deref().base.base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    )
}

pub unsafe fn Runtime_ThrowUsingAssignError(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_ThrowUsingAssignError(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ThrowUsingAssignError(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let isolate__ = isolate;
    Isolate::Throw(
        isolate__,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewTypeError(Isolate::factory(isolate__), message_template::kUsingAssign).op_deref().base.base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    )
}

pub unsafe fn Runtime_ThrowAwaitUsingAssignError(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_ThrowAwaitUsingAssignError(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ThrowAwaitUsingAssignError(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let isolate__ = isolate;
    Isolate::Throw(
        isolate__,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewTypeError(Isolate::factory(isolate__), message_template::kAwaitUsingAssign)
                .op_deref()
                .base
                .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    )
}

pub type RedeclarationType = i32;
pub mod redeclaration_type {
    pub const kSyntaxError: i32 = 0;
    pub const kTypeError: i32 = 1;
}

pub unsafe fn ThrowRedeclarationError(
    isolate: *mut Isolate,
    name: Handle_String_,
    redeclaration_type: RedeclarationType,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if redeclaration_type == redeclaration_type::kSyntaxError {
        let isolate__ = isolate;
        Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewSyntaxError_Handle_String_(
                    Isolate::factory(isolate__),
                    message_template::kVarRedeclaration,
                    name,
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        )
    } else {
        let isolate___2 = isolate;
        Isolate::Throw(
            isolate___2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String_(
                    Isolate::factory(isolate___2),
                    message_template::kVarRedeclaration,
                    name,
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        )
    }
}

// May throw a RedeclarationError.
pub unsafe fn DeclareGlobal(
    isolate: *mut Isolate,
    global: DirectHandle_JSGlobalObject,
    name: Handle_String_,
    value: Handle_Object,
    mut attr: PropertyAttributes,
    is_var: bool,
    redeclaration_type: RedeclarationType,
) -> Tagged_Object {
    let script_contexts = DirectHandle_ScriptContextTable::new(
        Context::script_context_table(
            JSGlobalObject::native_context(global.op_arrow().op_arrow().op_arrow()).op_arrow() as *const Context,
        ),
        isolate,
    );
    let mut lookup = rt::room!(VariableLookupResult);
    if ScriptContextTable::Lookup(
        script_contexts.op_arrow().op_arrow().op_arrow(),
        DirectHandle_String_::new_String_(name),
        &raw mut lookup,
    ) && IsLexicalVariableMode(lookup.mode)
    {
        // https://tc39.es/ecma262/#sec-globaldeclarationinstantiation 6.a:
        // If envRec.HasLexicalDeclaration(name) is true, throw a SyntaxError
        // exception.
        return ThrowRedeclarationError(isolate, name, redeclaration_type::kSyntaxError);
    }
    // Do the lookup own properties only, see ES5 erratum.
    let mut lookup_config: LookupIterator_Configuration = LookupIterator::OWN_SKIP_INTERCEPTOR;
    if !is_var {
        // For function declarations, use the interceptor on the declaration. For
        // non-functions, use it only on initialization.
        lookup_config = LookupIterator::OWN;
    }
    let mut it = rt::room!(LookupIterator);
    LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_8d631(
        &raw mut it,
        isolate,
        DirectHandle_JSAny::new_JSGlobalObject_DirectHandle_JSGlobalObject(global),
        DirectHandle_Name::new_String_(name),
        DirectHandle_JSAny::new_JSGlobalObject_DirectHandle_JSGlobalObject(global),
        lookup_config,
    );
    let maybe = JSReceiver::GetPropertyAttributes(&raw mut it);
    if maybe.IsNothing() {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    if LookupIterator::IsFound(&raw const it) {
        let old_attributes = Maybe_PropertyAttributes::FromJust(&raw const maybe);
        // Skip var re-declarations.
        if is_var {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
            );
        }
        if (old_attributes as i32 & DONT_DELETE as i32) != 0 {
            // Check whether we can reconfigure the existing property into a
            // function.
            if (old_attributes as i32 & READ_ONLY as i32) != 0
                || (old_attributes as i32 & DONT_ENUM as i32) != 0
                || LookupIterator::state(&raw const it) as i32 == LookupIterator::ACCESSOR as i32
            {
                // ECMA-262 section 15.1.11 GlobalDeclarationInstantiation 5.d:
                // If hasRestrictedGlobal is true, throw a SyntaxError exception.
                // ECMA-262 section 18.2.1.3 EvalDeclarationInstantiation 8.a.iv.1.b:
                // If fnDefinable is false, throw a TypeError exception.
                return ThrowRedeclarationError(isolate, name, redeclaration_type);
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
        if LookupIterator::state(&raw const it) as i32 == LookupIterator::ACCESSOR as i32 {
            LookupIterator::Delete(&raw mut it);
        }
    }
    if !is_var {
        LookupIterator::Restart(&raw mut it);
    }
    let isolate__ = isolate;
    if JSObject::DefineOwnPropertyIgnoreAttributes_Object_Handle(
        &raw mut it,
        value,
        attr,
        JSObject::DONT_FORCE_FIELD,
        enforce_define_semantics::kSet,
    )
    .IsEmpty()
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_DeclareModuleExports(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_DeclareModuleExports(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_DeclareModuleExports(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let declarations = DirectHandle_FixedArray::new_FixedArray(RuntimeArguments::at_FixedArray(&raw const args, 0));
    let closure = DirectHandle_JSFunction::new_JSFunction(RuntimeArguments::at_JSFunction(&raw const args, 1));
    let closure_feedback_cell_array = DirectHandle_ClosureFeedbackCellArray::new(
        if JSFunction::has_feedback_vector(closure.op_arrow().op_arrow().op_arrow()) {
            FeedbackVector::closure_feedback_cell_array(
                JSFunction::feedback_vector(closure.op_arrow().op_arrow().op_arrow()).op_arrow(),
            )
        } else {
            JSFunction::closure_feedback_cell_array(closure.op_arrow().op_arrow().op_arrow())
        },
        isolate,
    );
    let context = DirectHandle_Context::new_Tagged_Context_Isolate_ptr(Isolate::context(isolate), isolate);
    let exports = DirectHandle_FixedArray::new_Tagged_FixedArray_Isolate_ptr(
        SourceTextModule::regular_exports(
            Cast_SourceTextModule_4c08(
                Context::extension(context.op_arrow().op_arrow().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
        ),
        isolate,
    );
    let length = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
        &raw const (*declarations.op_arrow().op_arrow().op_arrow()).base.base,
    ));
    let for_with_handle_isolate = isolate;
    let mut i: u32 = 0;
    let mut should_exit: bool = i >= length;
    let mut for_with_handle_limit: u32 = i.wrapping_add(1024);
    while !should_exit && {
        should_exit = true;
        true
    } {
        {
            let _loop_scope = rt::scoped(HandleScope::new(for_with_handle_isolate));
            while i < length
                && (i < for_with_handle_limit || {
                    should_exit = false;
                    false
                })
            {
                let decl = TaggedArrayBase_FixedArray_Object::get(
                    declarations.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                    i,
                );
                let mut index: i32 = 0;
                let mut value = Tagged_Object::new();
                if IsSmi_Tagged_Object(decl) {
                    index = Smi::ToInt(decl);
                    Tagged_Object::op_assign(
                        &raw mut value,
                        ReadOnlyRoots::new_Isolate_ptr(isolate).tdz_hole_value().base.base.base,
                    );
                } else {
                    let sfi = DirectHandle_SharedFunctionInfo::new_Tagged_SharedFunctionInfo_Isolate_ptr(
                        Cast_SharedFunctionInfo_Object_Tagged(
                            TaggedArrayBase_FixedArray_Object::get(
                                declarations.op_arrow().op_arrow().op_arrow()
                                    as *const TaggedArrayBase_FixedArray_Object,
                                i,
                            ),
                            SourceLocation::CurrentIfDebug(),
                        ),
                        isolate,
                    );
                    i = i.wrapping_add(1);
                    let feedback_index = Smi::ToInt(TaggedArrayBase_FixedArray_Object::get(
                        declarations.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                        i,
                    ));
                    i = i.wrapping_add(1);
                    index = Smi::ToInt(TaggedArrayBase_FixedArray_Object::get(
                        declarations.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                        i,
                    ));
                    let feedback_cell = DirectHandle_FeedbackCell::new_Tagged_FeedbackCell(
                        TaggedArrayBase_ebc1::get(
                            closure_feedback_cell_array.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_ebc1,
                            feedback_index as u32,
                        ),
                        isolate,
                    );
                    {
                        let mut t_1 = rt::room!(Factory_JSFunctionBuilder);
                        Factory_JSFunctionBuilder::ctor(&raw mut t_1, isolate, sfi, context);
                        Tagged_Object::op_assign(
                            &raw mut value,
                            Factory_JSFunctionBuilder::Build(Factory_JSFunctionBuilder::set_feedback_cell(
                                &raw mut t_1,
                                feedback_cell,
                            ))
                            .op_deref()
                            .base
                            .base,
                        )
                    };
                }
                Cell::set_value(
                    Cast_Cell_Object_Tagged(
                        TaggedArrayBase_FixedArray_Object::get(
                            exports.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                            index.wrapping_sub(1) as u32,
                        ),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
                    value,
                    UPDATE_WRITE_BARRIER,
                );
                i = i.wrapping_add(1);
            }
        }
        for_with_handle_limit = for_with_handle_limit.wrapping_add(1024);
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_DeclareGlobals(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_DeclareGlobals(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_DeclareGlobals(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let declarations = DirectHandle_FixedArray::new_FixedArray(RuntimeArguments::at_FixedArray(&raw const args, 0));
    let closure = DirectHandle_JSFunction::new_JSFunction(RuntimeArguments::at_JSFunction(&raw const args, 1));
    let global = DirectHandle_JSGlobalObject::new_JSGlobalObject(Isolate::global_object(isolate));
    let context = DirectHandle_Context::new_Tagged_Context_Isolate_ptr(Isolate::context(isolate), isolate);
    let closure_feedback_cell_array = DirectHandle_ClosureFeedbackCellArray::new(
        if JSFunction::has_feedback_vector(closure.op_arrow().op_arrow().op_arrow()) {
            FeedbackVector::closure_feedback_cell_array(
                JSFunction::feedback_vector(closure.op_arrow().op_arrow().op_arrow()).op_arrow(),
            )
        } else {
            JSFunction::closure_feedback_cell_array(closure.op_arrow().op_arrow().op_arrow())
        },
        isolate,
    );
    // Traverse the name/value pairs and set the properties.
    let length = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
        &raw const (*declarations.op_arrow().op_arrow().op_arrow()).base.base,
    ));
    let for_with_handle_isolate = isolate;
    let mut i: u32 = 0;
    let mut should_exit: bool = i >= length;
    let mut for_with_handle_limit: u32 = i.wrapping_add(1024);
    while !should_exit && {
        should_exit = true;
        true
    } {
        {
            let _loop_scope = rt::scoped(HandleScope::new(for_with_handle_isolate));
            while i < length
                && (i < for_with_handle_limit || {
                    should_exit = false;
                    false
                })
            {
                let decl = Handle_Object::new_Tagged_Object_Isolate_ptr(
                    TaggedArrayBase_FixedArray_Object::get(
                        declarations.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                        i,
                    ),
                    isolate,
                );
                let mut name = Handle_String_::new();
                let mut value = Handle_Object::new();
                let is_var = IsString(decl.op_deref());
                if is_var {
                    name = Cast_String__Object_Handle(decl, SourceLocation::CurrentIfDebug());
                    value = Handle_Object::new_Undefined(FactoryBase_Factory::undefined_value(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                    ));
                } else {
                    let sfi = DirectHandle_SharedFunctionInfo::new_SharedFunctionInfo(
                        Cast_SharedFunctionInfo_Object_Handle(decl, SourceLocation::CurrentIfDebug()),
                    );
                    name = handle_String_(SharedFunctionInfo::Name(sfi.op_arrow().op_arrow().op_arrow()), isolate);
                    i = i.wrapping_add(1);
                    let index = Smi::ToInt(TaggedArrayBase_FixedArray_Object::get(
                        declarations.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                        i,
                    ));
                    let feedback_cell = DirectHandle_FeedbackCell::new_Tagged_FeedbackCell(
                        TaggedArrayBase_ebc1::get(
                            closure_feedback_cell_array.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_ebc1,
                            index as u32,
                        ),
                        isolate,
                    );
                    {
                        let mut t_1 = rt::room!(Factory_JSFunctionBuilder);
                        Factory_JSFunctionBuilder::ctor(&raw mut t_1, isolate, sfi, context);
                        value = Handle_Object::new_JSFunction(Factory_JSFunctionBuilder::Build(
                            Factory_JSFunctionBuilder::set_feedback_cell(&raw mut t_1, feedback_cell),
                        ));
                    }
                }
                // Compute the property attributes. According to ECMA-262,
                // the property must be non-configurable except in eval.
                let script = Cast_Script_HeapObject_Tagged(
                    SharedFunctionInfo::script(JSFunction::shared(closure.op_arrow().op_arrow().op_arrow()).op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                );
                let attr: PropertyAttributes = if Script::is_eval(script.op_arrow()) { NONE } else { DONT_DELETE };
                // https://tc39.es/ecma262/#sec-globaldeclarationinstantiation 5.d:
                // If hasRestrictedGlobal is true, throw a SyntaxError exception.
                let result =
                    DeclareGlobal(isolate, global, name, value, attr, is_var, redeclaration_type::kSyntaxError);
                if IsExceptionHole(result) {
                    return result;
                }
                i = i.wrapping_add(1);
            }
        }
        for_with_handle_limit = for_with_handle_limit.wrapping_add(1024);
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_InitializeDisposableStack(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_InitializeDisposableStack(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_InitializeDisposableStack(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let disposable_stack = Factory::NewJSDisposableStackBase(Isolate::factory(isolate));
    JSDisposableStackBase::InitializeJSDisposableStackBase(isolate, disposable_stack);
    Tagged_Object::new_TaggedImpl_1_usize(disposable_stack.op_deref().base.base)
}

pub unsafe fn AddToDisposableStack(
    isolate: *mut Isolate,
    stack: DirectHandle_JSDisposableStackBase,
    value: DirectHandle_JSAny,
    type_: DisposeMethodCallType,
    hint: DisposeMethodHint,
) -> Maybe_bool {
    let mut method = DirectHandle_Object::new();
    if !JSDisposableStackBase::CheckValueAndGetDisposeMethod(isolate, value, hint).To_Object(&raw mut method) {
        return Maybe_bool::new_NullMaybeType(kNullMaybe);
    }
    // Return the DisposableResource Record { [[ResourceValue]]: V, [[Hint]]:
    // hint, [[DisposeMethod]]: method }.
    JSDisposableStackBase::Add(
        isolate,
        stack,
        DirectHandle_Object::new_JSAny_DirectHandle_JSAny(value),
        method,
        type_,
        hint,
    );
    Just_bool_148(true)
}

pub unsafe fn Runtime_AddDisposableValue(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_AddDisposableValue(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_AddDisposableValue(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let stack = DirectHandle_JSDisposableStackBase::new_JSDisposableStackBase(
        RuntimeArguments::at_JSDisposableStackBase(&raw const args, 0),
    );
    let value = DirectHandle_JSAny::new_JSAny(RuntimeArguments::at_JSAny(&raw const args, 1));
    // a. If V is either null or undefined and hint is sync-dispose, return
    // unused.
    if !IsNullOrUndefined(value.op_deref().base) {
        if AddToDisposableStack(
            isolate,
            stack,
            value,
            dispose_method_call_type::kValueIsReceiver,
            dispose_method_hint::kSyncDispose,
        )
        .IsEmpty()
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
            );
        }
    }
    value.op_deref().base
}

pub unsafe fn Runtime_AddAsyncDisposableValue(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_AddAsyncDisposableValue(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_AddAsyncDisposableValue(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let stack = DirectHandle_JSDisposableStackBase::new_JSDisposableStackBase(
        RuntimeArguments::at_JSDisposableStackBase(&raw const args, 0),
    );
    let value = DirectHandle_JSAny::new_JSAny(RuntimeArguments::at_JSAny(&raw const args, 1));
    if AddToDisposableStack(
        isolate,
        stack,
        if IsNullOrUndefined(value.op_deref().base) {
            DirectHandle_JSAny::new_Undefined(FactoryBase_Factory::undefined_value(
                Isolate::factory(isolate) as *mut FactoryBase_Factory
            ))
        } else {
            value
        },
        dispose_method_call_type::kValueIsReceiver,
        dispose_method_hint::kAsyncDispose,
    )
    .IsEmpty()
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    value.op_deref().base
}

pub unsafe fn Runtime_DisposeDisposableStack(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_DisposeDisposableStack(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_DisposeDisposableStack(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let disposable_stack = DirectHandle_JSDisposableStackBase::new_JSDisposableStackBase(
        RuntimeArguments::at_JSDisposableStackBase(&raw const args, 0),
    );
    let continuation_token = DirectHandle_Smi::new_Smi(RuntimeArguments::at_Smi(&raw const args, 1));
    let continuation_error = RuntimeArguments::at_Object(&raw const args, 2);
    let continuation_message = RuntimeArguments::at_Object(&raw const args, 3);
    let has_await_using = DirectHandle_Smi::new_Smi(RuntimeArguments::at_Smi(&raw const args, 4));
    // If state is not kDisposed, then the disposing of the resources has
    // not started yet. So, if the continuation token is kRethrow we need
    // to set error and error message on the disposable stack.
    if JSDisposableStackBase::state(disposable_stack.op_arrow().op_arrow().op_arrow())
        != disposable_stack_state::kDisposed
        && continuation_token
            .op_deref()
            .base
            .op_eq_1_usize(Smi::FromInt(try_finally_continuation_token::kRethrowToken).base)
    {
        JSDisposableStackBase::set_error(
            disposable_stack.op_arrow().op_arrow().op_arrow(),
            Tagged_Union_Object_Hole::new_Object(continuation_error.op_deref()),
            UPDATE_WRITE_BARRIER,
        );
        JSDisposableStackBase::set_error_message(
            disposable_stack.op_arrow().op_arrow().op_arrow(),
            Tagged_Union_Object_Hole::new_Object(continuation_message.op_deref()),
            UPDATE_WRITE_BARRIER,
        );
    }
    JSDisposableStackBase::set_state(
        disposable_stack.op_arrow().op_arrow().op_arrow(),
        disposable_stack_state::kDisposed,
    );
    let mut result = DirectHandle_Object::new();
    let isolate__ = isolate;
    if !JSDisposableStackBase::DisposeResources(
        isolate,
        disposable_stack,
        Smi::ToInt(Tagged_Object::new_TaggedImpl_1_usize(has_await_using.op_deref().base)),
    )
    .To_Object(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    result.op_deref()
}

pub unsafe fn Runtime_HandleExceptionsInDisposeDisposableStack(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_HandleExceptionsInDisposeDisposableStack(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_HandleExceptionsInDisposeDisposableStack(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let disposable_stack = DirectHandle_JSDisposableStackBase::new_JSDisposableStackBase(
        RuntimeArguments::at_JSDisposableStackBase(&raw const args, 0),
    );
    let exception = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 1));
    let message = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 2));
    if !Isolate::is_catchable_by_javascript(isolate, exception.op_deref()) {
        return Isolate::Throw(isolate, exception.op_deref(), std::ptr::null_mut::<MessageLocation>(), false);
    }
    JSDisposableStackBase::HandleErrorInDisposal(isolate, disposable_stack, exception, message);
    Tagged_Object::new_TaggedImpl_1_usize(disposable_stack.op_deref().base.base)
}

pub unsafe fn DeclareEvalHelper(isolate: *mut Isolate, name: Handle_String_, value: Handle_Object) -> Tagged_Object {
    // Declarations are always made in a function, native, eval, or script
    // context, or a declaration block scope. Since this is called from eval, the
    // context passed is the context of the caller, which may be some nested
    // context and not the declaration context.
    let context = Handle_Context::new_Tagged_Context_Isolate_ptr(
        Context::declaration_context(Isolate::context(isolate).op_arrow()),
        isolate,
    );
    // Regular JS inside a module is always strict, so direct sloppy eval can
    // only reach a ModuleContext via debug-evaluate. Module contexts cannot be
    // extended (their extension slot holds the SourceTextModule), so disallow
    // hoisting var/function declarations into them altogether.
    if Context::IsModuleContext(context.op_arrow().op_arrow()) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewEvalError_Handle_String_(
                    Isolate::factory(isolate__),
                    message_template::kVarNotAllowedInEvalScope,
                    name,
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let is_var = IsUndefined(value.op_deref());
    let mut index: i32 = 0;
    let mut attributes: PropertyAttributes = 0;
    let mut init_flag: InitializationFlag = 0;
    let mut mode: VariableMode = 0;
    let holder = DirectHandle_Object::new_Object(Context::Lookup(
        context,
        name,
        DONT_FOLLOW_CHAINS,
        &raw mut index,
        &raw mut attributes,
        &raw mut init_flag,
        &raw mut mode,
        std::ptr::null_mut::<bool>(),
    ));
    let mut object = DirectHandle_JSObject::new();
    if attributes as i32 != ABSENT as i32 && IsJSGlobalObject(holder.op_deref()) {
        // https://tc39.es/ecma262/#sec-evaldeclarationinstantiation 8.a.iv.1.b:
        // If fnDefinable is false, throw a TypeError exception.
        return DeclareGlobal(
            isolate,
            Cast_JSGlobalObject_7838(holder, SourceLocation::CurrentIfDebug()),
            name,
            value,
            NONE,
            is_var,
            redeclaration_type::kTypeError,
        );
    }
    if Context::has_extension(context.op_arrow().op_arrow())
        && IsJSGlobalObject_Tagged_HeapObject(Context::extension(context.op_arrow().op_arrow()))
    {
        let global = DirectHandle_JSGlobalObject::new(
            Cast_JSGlobalObject_HeapObject_Tagged(
                Context::extension(context.op_arrow().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        return DeclareGlobal(isolate, global, name, value, NONE, is_var, redeclaration_type::kTypeError);
    } else if Context::IsScriptContext(context.op_arrow().op_arrow()) {
        let global = DirectHandle_JSGlobalObject::new(
            Cast_JSGlobalObject_54d4(
                Context::global_object(context.op_arrow().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        return DeclareGlobal(isolate, global, name, value, NONE, is_var, redeclaration_type::kTypeError);
    }
    if attributes as i32 != ABSENT as i32 {
        // For regular sloppy eval, conflicts with lexical bindings (and with the
        // implicit `arguments` binding in a non-simple parameter scope) are caught
        // at parse time by DeclarationScope::CheckConflictingVarDeclarations.
        // During debug-evaluate, deserializing a DebugEvaluateContext creates a
        // DeclarationScope that stops that check before reaching enclosing
        // contexts, so we can encounter lexical/read-only bindings here.
        if IsLexicalVariableMode(mode)
            || (attributes as i32 & READ_ONLY as i32) != 0
            || (index != Context::kNotFound
                && Context::IsFunctionContext(context.op_arrow().op_arrow())
                && !ScopeInfo::HasSimpleParameters(Context::scope_info(context.op_arrow().op_arrow()).op_arrow()))
        {
            return ThrowRedeclarationError(isolate, name, redeclaration_type::kSyntaxError);
        }
        // Skip var re-declarations.
        if is_var {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
            );
        }
        if index != Context::kNotFound {
            Context::Set(
                DirectHandle_Context::new_Context(context),
                index,
                DirectHandle_Object::new_Object(value),
                isolate,
            );
            let scope_info = Context::scope_info(context.op_arrow().op_arrow());
            let var_index: i32 = index.wrapping_sub(ScopeInfo::ContextHeaderLength(scope_info.op_arrow()));
            if ScopeInfo::ContextLocalMaybeAssignedFlag(scope_info.op_arrow(), var_index) == kNotAssigned {
                // Debug-evaluate can overwrite a context slot that was statically
                // marked kNotAssigned when the enclosing scope was parsed.
                Isolate::MarkContextSlotNotAssignedIsUnreliable(isolate);
            }
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
            );
        }
        object = Cast_JSObject_Object_DirectHandle(holder, SourceLocation::CurrentIfDebug());
    } else if Context::has_extension(context.op_arrow().op_arrow()) {
        object = direct_handle_JSObject(Context::extension_object(context.op_arrow().op_arrow()), isolate);
    } else if ScopeInfo::HasContextExtensionSlot(Context::scope_info(context.op_arrow().op_arrow()).op_arrow()) {
        object = DirectHandle_JSObject::new_JSObject(Factory::NewJSObject(
            Isolate::factory(isolate),
            DirectHandle_JSFunction::new_JSFunction(Isolate::context_extension_function(isolate)),
            allocation_type::kYoung,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        Context::set_extension(context.op_arrow().op_arrow(), object.op_deref().base, UPDATE_WRITE_BARRIER);
        let scope_info = Context::scope_info(context.op_arrow().op_arrow());
        if !ScopeInfo::SomeContextHasExtension(scope_info.op_arrow()) {
            ScopeInfo::mark_some_context_has_extension(scope_info.op_arrow());
            DependentCode::DeoptimizeDependencyGroups_ScopeInfo(
                isolate,
                scope_info,
                Flags_DependencyGroup_u32::new_DependencyGroup(DependentCode::kEmptyContextExtensionGroup),
            );
        }
    } else {
        let isolate___2 = isolate;
        return Isolate::Throw(
            isolate___2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewEvalError_Handle_String_(
                    Isolate::factory(isolate___2),
                    message_template::kVarNotAllowedInEvalScope,
                    name,
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let isolate___3 = isolate;
    if JSObject::SetOwnPropertyIgnoreAttributes(
        object,
        DirectHandle_Name::new_String_(name),
        DirectHandle_Object::new_Object(value),
        NONE,
    )
    .IsEmpty()
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___3).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_DeclareEvalFunction(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_DeclareEvalFunction(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_DeclareEvalFunction(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let name = RuntimeArguments::at_String_(&raw const args, 0);
    let value = RuntimeArguments::at_Object(&raw const args, 1);
    DeclareEvalHelper(isolate, name, value)
}

pub unsafe fn Runtime_DeclareEvalVar(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_DeclareEvalVar(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_DeclareEvalVar(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let name = RuntimeArguments::at_String_(&raw const args, 0);
    DeclareEvalHelper(
        isolate,
        name,
        Handle_Object::new_Undefined(FactoryBase_Factory::undefined_value(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        )),
    )
}

// Find the arguments of the JavaScript function invocation that called
// into C++ code. Collect these in a newly allocated array of handles.
pub unsafe fn GetCallerArguments(ret: *mut DirectHandleVector_Object, isolate: *mut Isolate) {
    // Find frame containing arguments passed to the caller.
    let mut it = rt::room!(JavaScriptStackFrameIterator);
    JavaScriptStackFrameIterator::ctor(&raw mut it, isolate);
    let frame = JavaScriptStackFrameIterator::frame(&raw const it);
    let mut functions = vector_Tagged_SharedFunctionInfo::new();
    let _functions = rt::guard(&raw mut functions);
    ((**(frame as *const *const JavaScriptFrame_vtable)).GetFunctions)(frame, &raw mut functions);
    if vector_Tagged_SharedFunctionInfo::size(&raw const functions) > 1 {
        let inlined_jsframe_index: i32 =
            (vector_Tagged_SharedFunctionInfo::size(&raw const functions) as i32).wrapping_sub(1);
        rt::large!(translated_values, TranslatedState);
        TranslatedState::ctor_JavaScriptFrame_ptr(translated_values, frame);
        let _translated_values = rt::guard(translated_values);
        TranslatedState::Prepare(translated_values, StackFrame::fp(frame as *const StackFrame));
        let mut argument_count: i32 = 0;
        let translated_frame = TranslatedState::GetArgumentsInfoFromJSFrameIndex(
            translated_values,
            inlined_jsframe_index,
            &raw mut argument_count,
        );
        let mut iter = TranslatedFrame::begin(translated_frame);
        // Skip the function.
        TranslatedFrame_iterator::op_post_inc(&raw mut iter, 0);
        // Skip the receiver.
        TranslatedFrame_iterator::op_post_inc(&raw mut iter, 0);
        argument_count = argument_count.wrapping_sub(1);
        DirectHandleVector_Object::ctor_Isolate(ret, isolate, argument_count as usize);
        let _param_data = rt::guard(ret);
        let mut should_deoptimize: bool = false;
        let mut i: i32 = 0;
        while i < argument_count {
            // If we materialize any object, we should deoptimize the frame because we
            // might alias an object that was eliminated by escape analysis.
            should_deoptimize = should_deoptimize
                || TranslatedValue::IsMaterializedObject(TranslatedFrame_iterator::op_arrow(&raw mut iter));
            let value = DirectHandle_Object::new_Object(TranslatedValue::GetValue(TranslatedFrame_iterator::op_arrow(
                &raw mut iter,
            )));
            *DirectHandleVector_Object::op_index(ret, i as usize) = value;
            TranslatedFrame_iterator::op_post_inc(&raw mut iter, 0);
            i = i.wrapping_add(1);
        }
        if should_deoptimize {
            TranslatedState::StoreMaterializedValuesAndDeopt(translated_values, frame);
        }
        _param_data.forget();
    } else {
        let args_count: u32 = JavaScriptFrame::GetActualArgumentCount(frame);
        DirectHandleVector_Object::ctor_Isolate(ret, isolate, args_count as usize);
        let _param_data_2 = rt::guard(ret);
        for i in 0..args_count {
            let val = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
                CommonFrameWithJSLinkage::GetParameter(frame as *const CommonFrameWithJSLinkage, i as i32),
                isolate,
            );
            *DirectHandleVector_Object::op_index(ret, i as usize) = val;
        }
        _param_data_2.forget();
    }
}

pub unsafe fn NewSloppyArguments_HandleArguments(
    isolate: *mut Isolate,
    callee: DirectHandle_JSFunction,
    mut parameters: HandleArguments,
    argument_count: u32,
) -> DirectHandle_JSObject {
    rt::check!(
        !IsDerivedConstructor(SharedFunctionInfo::kind(
            JSFunction::shared(callee.op_arrow().op_arrow().op_arrow()).op_arrow()
        )),
        V8_Fatal,
        c"!IsDerivedConstructor(callee->shared()->kind())"
    );
    rt::check!(
        SharedFunctionInfo::has_simple_parameters(
            JSFunction::shared(callee.op_arrow().op_arrow().op_arrow()).op_arrow()
        ),
        V8_Fatal,
        c"callee->shared()->has_simple_parameters()"
    );
    let result = DirectHandle_JSObject::new_JSObject(Factory::NewSloppyArgumentsObject(
        Isolate::factory(isolate),
        callee,
        argument_count as i32,
    ));
    // Allocate the elements if needed.
    let parameter_count = SharedFunctionInfo::internal_formal_parameter_count_without_receiver(
        JSFunction::shared(callee.op_arrow().op_arrow().op_arrow()).op_arrow(),
    ) as u32;
    if argument_count > 0 {
        if parameter_count > 0 {
            let mapped_count: u32 = argument_count.min(parameter_count);
            // Store the context and the arguments array at the beginning of the
            // parameter map.
            let context = DirectHandle_Context::new_Tagged_Context_Isolate_ptr(Isolate::context(isolate), isolate);
            let arguments = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                argument_count,
                allocation_type::kYoung,
                AllocationHint::new(),
            ));
            let parameter_map = FactoryBase_Factory::NewSloppyArgumentsElements(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                mapped_count,
                context,
                arguments,
                allocation_type::kYoung,
            );
            let aliased_map = Context::fast_aliased_arguments_map(
                Isolate::native_context(isolate).op_arrow().op_arrow() as *const Context,
            );
            let _cmp = CmpEQImpl_i32_i32(
                Map::instance_size(aliased_map.op_arrow()),
                Map::instance_size(
                    HeapObject::map(&raw const (*result.op_arrow().op_arrow().op_arrow()).base.base).op_arrow(),
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"aliased_map->instance_size() == result->map()->instance_size()");
            HeapObject::set_map(&raw mut (*result.op_arrow().op_arrow().op_arrow()).base.base, isolate, aliased_map);
            JSObject::set_elements(
                result.op_arrow().op_arrow().op_arrow(),
                Tagged_FixedArrayBase::new_SloppyArgumentsElements(parameter_map.op_deref()),
                UPDATE_WRITE_BARRIER,
            );
            // Loop over the actual parameters backwards.
            let mut index: u32 = argument_count.wrapping_sub(1);
            while index >= mapped_count {
                // These go directly in the arguments array and have no
                // corresponding slot in the parameter map.
                TaggedArrayBase_FixedArray_Object::set(
                    arguments.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                    index,
                    HandleArguments::op_index(&raw mut parameters, index as i32),
                    TaggedArrayBase_FixedArray_Object::kDefaultMode,
                );
                index = index.wrapping_sub(1);
            }
            let scope_info = DirectHandle_ScopeInfo::new_Tagged_ScopeInfo_Isolate_ptr(
                SharedFunctionInfo::scope_info(JSFunction::shared(callee.op_arrow().op_arrow().op_arrow()).op_arrow()),
                isolate,
            );
            // First mark all mappable slots as unmapped and copy the values into the
            // arguments object.
            for i in 0..mapped_count {
                TaggedArrayBase_FixedArray_Object::set(
                    arguments.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                    i,
                    HandleArguments::op_index(&raw mut parameters, i as i32),
                    TaggedArrayBase_FixedArray_Object::kDefaultMode,
                );
                SloppyArgumentsElements::set_mapped_entries(
                    parameter_map.op_arrow().op_arrow().op_arrow(),
                    i,
                    Tagged_Union_Smi_Hole::new_TheHole(
                        FactoryBase_Factory::the_hole_value(Isolate::factory(isolate) as *mut FactoryBase_Factory)
                            .op_deref(),
                    ),
                );
            }
            // Walk all context slots to find context allocated parameters. Mark each
            // found parameter as mapped.
            let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
            let mut i: i32 = 0;
            while i < ScopeInfo::ContextLocalCount(scope_info.op_arrow().op_arrow().op_arrow()) {
                'next: {
                    if !ScopeInfo::ContextLocalIsParameter(scope_info.op_arrow().op_arrow().op_arrow(), i) {
                        break 'next;
                    }
                    let parameter =
                        ScopeInfo::ContextLocalParameterNumber(scope_info.op_arrow().op_arrow().op_arrow(), i);
                    if parameter >= mapped_count {
                        break 'next;
                    }
                    FixedArray::set_the_hole_ReadOnlyRoots(
                        arguments.op_arrow().op_arrow().op_arrow(),
                        roots,
                        parameter,
                    );
                    let slot = Smi::FromInt(
                        ScopeInfo::ContextHeaderLength(scope_info.op_arrow().op_arrow().op_arrow()).wrapping_add(i),
                    );
                    SloppyArgumentsElements::set_mapped_entries(
                        parameter_map.op_arrow().op_arrow().op_arrow(),
                        parameter,
                        Tagged_Union_Smi_Hole::new_Smi(slot),
                    );
                }
                i = i.wrapping_add(1);
            }
        } else {
            // If there is no aliasing, the arguments object elements are not
            // special in any way.
            let elements = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                argument_count,
                allocation_type::kYoung,
                AllocationHint::new(),
            ));
            JSObject::set_elements(
                result.op_arrow().op_arrow().op_arrow(),
                Tagged_FixedArrayBase::new_FixedArray(elements.op_deref()),
                UPDATE_WRITE_BARRIER,
            );
            for i in 0..argument_count {
                TaggedArrayBase_FixedArray_Object::set(
                    elements.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                    i,
                    HandleArguments::op_index(&raw mut parameters, i as i32),
                    TaggedArrayBase_FixedArray_Object::kDefaultMode,
                );
            }
        }
    }
    result
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HandleArguments {
    pub array_: Vector_const_DirectHandle_Object,
}

impl HandleArguments {
    // If direct handles are enabled, it is the responsibility of the caller to
    // ensure that the memory pointed to by `array` is scanned during CSS, e.g.,
    // it comes from a `DirectHandleVector<Object>`.
    #[inline]
    pub unsafe fn new(array: Vector_const_DirectHandle_Object) -> Self { Self { array_: array } }

    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: i32) -> Tagged_Object {
        (*(*this).array_.op_index(index as usize)).op_deref()
    }
}

pub unsafe fn Runtime_NewSloppyArguments(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_NewSloppyArguments(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_NewSloppyArguments(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let callee = DirectHandle_JSFunction::new_JSFunction(RuntimeArguments::at_JSFunction(&raw const args, 0));
    // This generic runtime function can also be used when the caller has been
    // inlined, we use the slow but accurate {GetCallerArguments}.
    let mut arguments = rt::room!(DirectHandleVector_Object);
    GetCallerArguments(&raw mut arguments, isolate);
    let _arguments = rt::guard(&raw mut arguments);
    let argument_getter = HandleArguments::new(Vector_const_DirectHandle_Object::new_DirectHandle_Object_ptr(
        DirectHandleVector_Object::data(&raw mut arguments),
        DirectHandleVector_Object::size(&raw const arguments),
    ));
    Tagged_Object::new_TaggedImpl_1_usize(
        NewSloppyArguments_HandleArguments(
            isolate,
            callee,
            argument_getter,
            DirectHandleVector_Object::size(&raw const arguments) as u32,
        )
        .op_deref()
        .base
        .base,
    )
}

pub unsafe fn Runtime_NewStrictArguments(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_NewStrictArguments(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_NewStrictArguments(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let callee = DirectHandle_JSFunction::new_JSFunction(RuntimeArguments::at_JSFunction(&raw const args, 0));
    // This generic runtime function can also be used when the caller has been
    // inlined, we use the slow but accurate {GetCallerArguments}.
    let mut arguments = rt::room!(DirectHandleVector_Object);
    GetCallerArguments(&raw mut arguments, isolate);
    let _arguments = rt::guard(&raw mut arguments);
    let argument_count = DirectHandleVector_Object::size(&raw const arguments) as i32;
    let result = DirectHandle_JSObject::new_JSObject(Factory::NewArgumentsObject(
        Isolate::factory(isolate),
        callee,
        argument_count,
    ));
    if argument_count != 0 {
        let array = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            argument_count as u32,
            allocation_type::kYoung,
            AllocationHint::new(),
        ));
        let no_gc = DisallowGarbageCollection::new();
        let mut mode = rt::room!(WriteBarrierModeScope);
        HeapObject::GetWriteBarrierMode(
            &raw mut mode,
            &raw mut (*array.op_arrow().op_arrow().op_arrow()).base.base.base,
            no_gc,
        );
        let _mode = rt::guard(&raw mut mode);
        for i in 0..argument_count {
            TaggedArrayBase_FixedArray_Object::set(
                array.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                i as u32,
                (*DirectHandleVector_Object::op_index(&raw mut arguments, i as usize)).op_deref(),
                WriteBarrierModeScope::op_deref(&raw mut mode),
            );
        }
        JSObject::set_elements(
            result.op_arrow().op_arrow().op_arrow(),
            Tagged_FixedArrayBase::new_FixedArray(array.op_deref()),
            UPDATE_WRITE_BARRIER,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.op_deref().base.base)
}

pub unsafe fn Runtime_NewRestParameter(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_NewRestParameter(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_NewRestParameter(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let callee = DirectHandle_JSFunction::new_JSFunction(RuntimeArguments::at_JSFunction(&raw const args, 0));
    let start_index = SharedFunctionInfo::internal_formal_parameter_count_without_receiver(
        JSFunction::shared(callee.op_arrow().op_arrow().op_arrow()).op_arrow(),
    ) as i32;
    // This generic runtime function can also be used when the caller has been
    // inlined, we use the slow but accurate {GetCallerArguments}.
    let mut arguments = rt::room!(DirectHandleVector_Object);
    GetCallerArguments(&raw mut arguments, isolate);
    let _arguments = rt::guard(&raw mut arguments);
    let argument_count = DirectHandleVector_Object::size(&raw const arguments) as i32;
    let num_elements: i32 = argument_count.wrapping_sub(start_index).max(0);
    let result = DirectHandle_JSObject::new_JSArray(Factory::NewJSArray_ElementsKind(
        Isolate::factory(isolate),
        PACKED_ELEMENTS,
        num_elements as u32,
        num_elements as u32,
        array_storage_allocation_mode::DONT_INITIALIZE_ARRAY_ELEMENTS,
        allocation_type::kYoung,
    ));
    if num_elements == 0 {
        return Tagged_Object::new_TaggedImpl_1_usize(result.op_deref().base.base);
    }
    {
        let no_gc = DisallowGarbageCollection::new();
        let elements = Cast_FixedArray_FixedArrayBase_Tagged(
            JSObject::elements(result.op_arrow().op_arrow().op_arrow()),
            SourceLocation::CurrentIfDebug(),
        );
        let mut mode = rt::room!(WriteBarrierModeScope);
        HeapObject::GetWriteBarrierMode(&raw mut mode, &raw mut (*elements.op_arrow()).base.base.base, no_gc);
        let _mode = rt::guard(&raw mut mode);
        for i in 0..num_elements {
            TaggedArrayBase_FixedArray_Object::set(
                elements.op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                i as u32,
                (*DirectHandleVector_Object::op_index(&raw mut arguments, i.wrapping_add(start_index) as usize))
                    .op_deref(),
                WriteBarrierModeScope::op_deref(&raw mut mode),
            );
        }
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.op_deref().base.base)
}

pub unsafe fn Runtime_NewClosure(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_NewClosure(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_NewClosure(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let shared = DirectHandle_SharedFunctionInfo::new_SharedFunctionInfo(RuntimeArguments::at_SharedFunctionInfo(
        &raw const args,
        0,
    ));
    let feedback_cell =
        DirectHandle_FeedbackCell::new_FeedbackCell(RuntimeArguments::at_FeedbackCell(&raw const args, 1));
    let context = DirectHandle_Context::new_Tagged_Context_Isolate_ptr(Isolate::context(isolate), isolate);
    {
        let mut t_1 = rt::room!(Factory_JSFunctionBuilder);
        Factory_JSFunctionBuilder::ctor(&raw mut t_1, isolate, shared, context);
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory_JSFunctionBuilder::Build(Factory_JSFunctionBuilder::set_allocation_type(
                Factory_JSFunctionBuilder::set_feedback_cell(&raw mut t_1, feedback_cell),
                allocation_type::kYoung,
            ))
            .op_deref()
            .base
            .base,
        )
    }
}

pub unsafe fn Runtime_NewFunctionContext(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_NewFunctionContext(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_NewFunctionContext(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let scope_info = DirectHandle_ScopeInfo::new_ScopeInfo(RuntimeArguments::at_ScopeInfo(&raw const args, 0));
    let outer = DirectHandle_Context::new_Tagged_Context_Isolate_ptr(Isolate::context(isolate), isolate);
    Tagged_Object::new_TaggedImpl_1_usize(
        Factory::NewFunctionContext(Isolate::factory(isolate), outer, scope_info).op_deref().base.base,
    )
}

pub unsafe fn Runtime_PushWithContext(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_PushWithContext(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_PushWithContext(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let extension_object = DirectHandle_JSReceiver::new_JSReceiver(RuntimeArguments::at_JSReceiver(&raw const args, 0));
    let scope_info = DirectHandle_ScopeInfo::new_ScopeInfo(RuntimeArguments::at_ScopeInfo(&raw const args, 1));
    let current = DirectHandle_Context::new_Tagged_Context_Isolate_ptr(Isolate::context(isolate), isolate);
    Tagged_Object::new_TaggedImpl_1_usize(
        Factory::NewWithContext(Isolate::factory(isolate), current, scope_info, extension_object).op_deref().base.base,
    )
}

pub unsafe fn Runtime_PushCatchContext(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_PushCatchContext(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_PushCatchContext(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let thrown_object = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 0));
    let scope_info = DirectHandle_ScopeInfo::new_ScopeInfo(RuntimeArguments::at_ScopeInfo(&raw const args, 1));
    let current = DirectHandle_Context::new_Tagged_Context_Isolate_ptr(Isolate::context(isolate), isolate);
    Tagged_Object::new_TaggedImpl_1_usize(
        Factory::NewCatchContext(Isolate::factory(isolate), current, scope_info, thrown_object).op_deref().base.base,
    )
}

pub unsafe fn Runtime_PushBlockContext(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_PushBlockContext(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_PushBlockContext(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let scope_info = DirectHandle_ScopeInfo::new_ScopeInfo(RuntimeArguments::at_ScopeInfo(&raw const args, 0));
    let current = DirectHandle_Context::new_Tagged_Context_Isolate_ptr(Isolate::context(isolate), isolate);
    Tagged_Object::new_TaggedImpl_1_usize(
        Factory::NewBlockContext(Isolate::factory(isolate), current, scope_info).op_deref().base.base,
    )
}

pub unsafe fn Runtime_DeleteLookupSlot(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_DeleteLookupSlot(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_DeleteLookupSlot(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let name = RuntimeArguments::at_String_(&raw const args, 0);
    let mut index: i32 = 0;
    let mut attributes: PropertyAttributes = 0;
    let mut flag: InitializationFlag = 0;
    let mut mode: VariableMode = 0;
    let context = Handle_Context::new_Tagged_Context_Isolate_ptr(Isolate::context(isolate), isolate);
    let holder = DirectHandle_Object::new_Object(Context::Lookup(
        context,
        name,
        FOLLOW_CHAINS,
        &raw mut index,
        &raw mut attributes,
        &raw mut flag,
        &raw mut mode,
        std::ptr::null_mut::<bool>(),
    ));
    // If the slot was not found the result is true.
    if holder.is_null() {
        // In case of JSProxy, an exception might have been thrown.
        if Isolate::has_exception(isolate) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
            );
        }
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).true_value().base.base.base,
        );
    }
    // If the slot was found in a context or in module imports and exports it
    // should be DONT_DELETE.
    if IsContext(holder.op_deref()) || IsSourceTextModule(holder.op_deref()) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).false_value().base.base.base,
        );
    }
    // The slot was found in a JSReceiver, either a context extension object,
    // the global object, or the subject of a with.  Try to delete it
    // (respecting DONT_DELETE).
    let object = Cast_JSReceiver_Object_DirectHandle(holder, SourceLocation::CurrentIfDebug());
    let result = JSReceiver::DeleteProperty_Isolate_ptr(
        isolate,
        object,
        DirectHandle_Name::new_String_(name),
        language_mode::kSloppy,
    );
    if result.IsEmpty() {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        ReadOnlyRoots::new_Isolate_ptr(isolate)
            .boolean_value(Maybe_bool::FromJust_const(&raw const result))
            .base
            .base
            .base,
    )
}

pub unsafe fn LoadLookupSlot(
    isolate: *mut Isolate,
    name: Handle_String_,
    should_throw: ShouldThrow,
    receiver_return: *mut Handle_Object,
) -> MaybeDirectHandle_Object {
    let mut index: i32 = 0;
    let mut attributes: PropertyAttributes = 0;
    let mut flag: InitializationFlag = 0;
    let mut mode: VariableMode = 0;
    let context = Handle_Context::new_Tagged_Context_Isolate_ptr(Isolate::context(isolate), isolate);
    let holder = Context::Lookup(
        context,
        name,
        FOLLOW_CHAINS,
        &raw mut index,
        &raw mut attributes,
        &raw mut flag,
        &raw mut mode,
        std::ptr::null_mut::<bool>(),
    );
    if Isolate::has_exception(isolate) {
        return MaybeDirectHandle_Object::new();
    }
    if !holder.base.is_null() && IsSourceTextModule(holder.op_deref()) {
        let receiver = Handle_Object::new_Undefined(FactoryBase_Factory::undefined_value(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        ));
        let mut value = SourceTextModule::LoadVariable(
            isolate,
            DirectHandle_SourceTextModule::new_SourceTextModule(Cast_SourceTextModule_Object_Handle(
                holder,
                SourceLocation::CurrentIfDebug(),
            )),
            index,
        );
        // Check for uninitialized bindings. This looks at the value rather than
        // at {flag}, so that it also covers imports, whose cell belongs to the
        // exporting module. The hole must never escape as a value.
        if IsTdzHole(value.op_deref()) {
            let isolate__ = isolate;
            Isolate::Throw(
                isolate__,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewReferenceError_Handle_String_(
                        Isolate::factory(isolate__),
                        message_template::kNotDefined,
                        name,
                    )
                    .op_deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
        }
        if !receiver_return.is_null() {
            *receiver_return = receiver;
        }
        return MaybeDirectHandle_Object::new_Object(value);
    }
    if index != Context::kNotFound {
        let holder_context =
            DirectHandle_Context::new_Context(Cast_Context_Object_Handle(holder, SourceLocation::CurrentIfDebug()));
        // If the "property" we were looking for is a local variable, the
        // receiver is the global object; see ECMA-262, 3rd., 10.1.6 and 10.2.3.
        let receiver = Handle_Object::new_Undefined(FactoryBase_Factory::undefined_value(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        ));
        // Check for uninitialized bindings.
        if flag == kNeedsInitialization
            && Context::IsElementTdzHole(holder_context.op_arrow().op_arrow().op_arrow(), index)
        {
            let isolate___2 = isolate;
            Isolate::Throw(
                isolate___2,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewReferenceError_Handle_String_(
                        Isolate::factory(isolate___2),
                        message_template::kNotDefined,
                        name,
                    )
                    .op_deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
        }
        if !receiver_return.is_null() {
            *receiver_return = receiver;
        }
        let mut value = Context::Get(holder_context, index, isolate);
        return MaybeDirectHandle_Object::new_Object_DirectHandle_Object(value);
    }
    // Otherwise, if the slot was found the holder is a context extension
    // object, subject of a with, or a global object.  We read the named
    // property from it.
    if !holder.base.is_null() {
        // No need to unhole the value here.  This is taken care of by the
        // GetProperty function.
        let mut value = DirectHandle_Object::new();
        if !Object::GetProperty_Isolate_ptr(
            isolate,
            DirectHandle_JSAny::new_JSAny(Cast_JSAny_Object_Handle(holder, SourceLocation::CurrentIfDebug())),
            DirectHandle_Name::new_String_(name),
        )
        .To_Object_DirectHandle_Object_ptr(&raw mut value)
        {
            return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
        }
        if !receiver_return.is_null() {
            *receiver_return = if IsJSGlobalObject(holder.op_deref()) || IsJSContextExtensionObject(holder.op_deref()) {
                Cast_Object_Undefined_Handle(
                    FactoryBase_Factory::undefined_value(Isolate::factory(isolate) as *mut FactoryBase_Factory),
                    SourceLocation::CurrentIfDebug(),
                )
            } else {
                holder
            };
        }
        return MaybeDirectHandle_Object::new_Object_DirectHandle_Object(value);
    }
    if should_throw as i32 == kThrowOnError as i32 {
        let isolate___3 = isolate;
        Isolate::Throw(
            isolate___3,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewReferenceError_Handle_String_(
                    Isolate::factory(isolate___3),
                    message_template::kNotDefined,
                    name,
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
    }
    // The property doesn't exist - return undefined.
    if !receiver_return.is_null() {
        *receiver_return = Handle_Object::new_Undefined(FactoryBase_Factory::undefined_value(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
        ));
    }
    MaybeDirectHandle_Object::new_Undefined(FactoryBase_Factory::undefined_value(
        Isolate::factory(isolate) as *mut FactoryBase_Factory
    ))
}

pub unsafe fn Runtime_LoadLookupSlot(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_LoadLookupSlot(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_LoadLookupSlot(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let name = RuntimeArguments::at_String_(&raw const args, 0);
    let mut result__ = DirectHandle_Object::new();
    let isolate__ = isolate;
    if !LoadLookupSlot(isolate, name, kThrowOnError, std::ptr::null_mut::<Handle_Object>()).To_Object(&raw mut result__)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    result__.op_deref()
}

pub unsafe fn Runtime_LoadLookupSlotInsideTypeof(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_LoadLookupSlotInsideTypeof(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_LoadLookupSlotInsideTypeof(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let name = RuntimeArguments::at_String_(&raw const args, 0);
    let mut result__ = DirectHandle_Object::new();
    let isolate__ = isolate;
    if !LoadLookupSlot(isolate, name, kDontThrow, std::ptr::null_mut::<Handle_Object>()).To_Object(&raw mut result__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    result__.op_deref()
}

pub unsafe fn Runtime_LoadLookupSlotForCall(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> ObjectPair {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_LoadLookupSlotForCall(args, isolate)
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_LoadLookupSlotForCall(args: RuntimeArguments, isolate: *mut Isolate) -> ObjectPair {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let name = RuntimeArguments::at_String_(&raw const args, 0);
    let mut value = DirectHandle_Object::new();
    let mut receiver = Handle_Object::new();
    if !LoadLookupSlot(isolate, name, kThrowOnError, &raw mut receiver).To_Object(&raw mut value) {
        return MakePair(
            Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base),
            Tagged_Object::new(),
        );
    }
    MakePair(value.op_deref(), receiver.op_deref())
}

pub unsafe fn Runtime_LoadLookupSlotForCall_Baseline(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_LoadLookupSlotForCall_Baseline(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_LoadLookupSlotForCall_Baseline(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let name = RuntimeArguments::at_String_(&raw const args, 0);
    // Output pair is returned into two consecutive stack slots.
    let value_ret = RuntimeArguments::slot_from_address_at(&raw const args, 1, 0);
    let receiver_ret = RuntimeArguments::slot_from_address_at(&raw const args, 1, -1);
    let mut receiver = Handle_Object::new();
    let mut value = DirectHandle_Object::new();
    if !LoadLookupSlot(isolate, name, kThrowOnError, &raw mut receiver).ToHandle_Object(&raw mut value) {
        value_ret.store(Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        ));
        receiver_ret.store(Tagged_Object::new());
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    value_ret.store(value.op_deref());
    receiver_ret.store(receiver.op_deref());
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn StoreLookupSlot(
    isolate: *mut Isolate,
    context: Handle_Context,
    name: Handle_String_,
    mut value: DirectHandle_Object,
    language_mode: LanguageMode,
    context_lookup_flags: ContextLookupFlags,
) -> MaybeDirectHandle_Object {
    let mut index: i32 = 0;
    let mut attributes: PropertyAttributes = 0;
    let mut flag: InitializationFlag = 0;
    let mut mode: VariableMode = 0;
    let mut is_sloppy_function_name = false;
    let holder = Context::Lookup(
        context,
        name,
        context_lookup_flags,
        &raw mut index,
        &raw mut attributes,
        &raw mut flag,
        &raw mut mode,
        &raw mut is_sloppy_function_name,
    );
    if holder.base.is_null() {
        // In case of JSProxy, an exception might have been thrown.
        if Isolate::has_exception(isolate) {
            return MaybeDirectHandle_Object::new();
        }
    } else if IsSourceTextModule(holder.op_deref()) {
        let module = DirectHandle_SourceTextModule::new_SourceTextModule(Cast_SourceTextModule_Object_Handle(
            holder,
            SourceLocation::CurrentIfDebug(),
        ));
        // Check for uninitialized bindings, see LoadLookupSlot.
        if IsTdzHole(SourceTextModule::LoadVariable(isolate, module, index).op_deref()) {
            let isolate__ = isolate;
            Isolate::Throw(
                isolate__,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewReferenceError_Handle_String_(
                        Isolate::factory(isolate__),
                        message_template::kNotDefined,
                        name,
                    )
                    .op_deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
        }
        if (attributes as i32 & READ_ONLY as i32) == 0 {
            SourceTextModule::StoreVariable(module, index, value);
        } else {
            let isolate___2 = isolate;
            Isolate::Throw(
                isolate___2,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError(Isolate::factory(isolate___2), message_template::kConstAssign)
                        .op_deref()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
        }
        return MaybeDirectHandle_Object::new_Object_DirectHandle_Object(value);
    }
    // The property was found in a context slot.
    if index != Context::kNotFound {
        let holder_context = Cast_Context_Object_Handle(holder, SourceLocation::CurrentIfDebug());
        if flag == kNeedsInitialization && Context::IsElementTdzHole(holder_context.op_arrow().op_arrow(), index) {
            let isolate___3 = isolate;
            Isolate::Throw(
                isolate___3,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewReferenceError_Handle_String_(
                        Isolate::factory(isolate___3),
                        message_template::kNotDefined,
                        name,
                    )
                    .op_deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
        }
        if (attributes as i32 & READ_ONLY as i32) == 0 {
            Context::Set(DirectHandle_Context::new_Context(holder_context), index, value, isolate);
            let scope_info = Context::scope_info(holder_context.op_arrow().op_arrow());
            let var_index: i32 = index.wrapping_sub(ScopeInfo::ContextHeaderLength(scope_info.op_arrow()));
            if ScopeInfo::ContextLocalMaybeAssignedFlag(scope_info.op_arrow(), var_index) == kNotAssigned {
                // Debug-evaluate can overwrite a context slot that was statically
                // marked kNotAssigned when the enclosing scope was parsed.
                Isolate::MarkContextSlotNotAssignedIsUnreliable(isolate);
            }
        } else if !is_sloppy_function_name || is_strict(language_mode) {
            let isolate___4 = isolate;
            Isolate::Throw(
                isolate___4,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError(Isolate::factory(isolate___4), message_template::kConstAssign)
                        .op_deref()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
        }
        return MaybeDirectHandle_Object::new_Object_DirectHandle_Object(value);
    }
    // Slow case: The property is not in a context slot.  It is either in a
    // context extension object, a property of the subject of a with, or a
    // property of the global object.
    let mut object = DirectHandle_JSReceiver::new();
    if attributes as i32 != ABSENT as i32 {
        // The property exists on the holder.
        object = DirectHandle_JSReceiver::new_JSReceiver(Cast_JSReceiver_Object_Handle(
            holder,
            SourceLocation::CurrentIfDebug(),
        ));
    } else if is_strict(language_mode) {
        let isolate___5 = isolate;
        Isolate::Throw(
            isolate___5,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewReferenceError_Handle_String_(
                    Isolate::factory(isolate___5),
                    message_template::kNotDefined,
                    name,
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
    } else {
        // If absent in sloppy mode: add the property to the global object.
        object = DirectHandle_JSReceiver::new_JSGlobalObject_DirectHandle_JSGlobalObject(direct_handle_JSGlobalObject(
            Context::global_object(context.op_arrow().op_arrow()),
            isolate,
        ));
    }
    if !Object::SetProperty_Isolate_ptr(
        isolate,
        DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(object),
        DirectHandle_Name::new_String_(name),
        value,
        store_origin::kMaybeKeyed,
        Nothing_ShouldThrow(),
    )
    .To_Object_DirectHandle_Object_ptr(&raw mut value)
    {
        return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
    }
    MaybeDirectHandle_Object::new_Object_DirectHandle_Object(value)
}

pub unsafe fn Runtime_StoreLookupSlot_Sloppy(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_StoreLookupSlot_Sloppy(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_StoreLookupSlot_Sloppy(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let name = RuntimeArguments::at_String_(&raw const args, 0);
    let value = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 1));
    let context = Handle_Context::new_Tagged_Context_Isolate_ptr(Isolate::context(isolate), isolate);
    let mut result__ = DirectHandle_Object::new();
    let isolate__ = isolate;
    if !StoreLookupSlot(isolate, context, name, value, language_mode::kSloppy, FOLLOW_CHAINS)
        .To_Object(&raw mut result__)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    result__.op_deref()
}

pub unsafe fn Runtime_StoreLookupSlot_Strict(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_StoreLookupSlot_Strict(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_StoreLookupSlot_Strict(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let name = RuntimeArguments::at_String_(&raw const args, 0);
    let value = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 1));
    let context = Handle_Context::new_Tagged_Context_Isolate_ptr(Isolate::context(isolate), isolate);
    let mut result__ = DirectHandle_Object::new();
    let isolate__ = isolate;
    if !StoreLookupSlot(isolate, context, name, value, language_mode::kStrict, FOLLOW_CHAINS)
        .To_Object(&raw mut result__)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    result__.op_deref()
}

pub unsafe fn Runtime_StoreLookupSlot_SloppyHoisting(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_StoreLookupSlot_SloppyHoisting(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_StoreLookupSlot_SloppyHoisting(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let name = RuntimeArguments::at_String_(&raw const args, 0);
    let value = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 1));
    let lookup_flags: ContextLookupFlags = DONT_FOLLOW_CHAINS;
    let declaration_context = Handle_Context::new_Tagged_Context_Isolate_ptr(
        Context::declaration_context(Isolate::context(isolate).op_arrow()),
        isolate,
    );
    let mut result__ = DirectHandle_Object::new();
    let isolate__ = isolate;
    if !StoreLookupSlot(isolate, declaration_context, name, value, language_mode::kSloppy, lookup_flags)
        .To_Object(&raw mut result__)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    result__.op_deref()
}

pub unsafe fn Runtime_StoreGlobalNoHoleCheckForReplLetOrConst(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_StoreGlobalNoHoleCheckForReplLetOrConst(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_StoreGlobalNoHoleCheckForReplLetOrConst(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let name = DirectHandle_String_::new_String_(RuntimeArguments::at_String_(&raw const args, 0));
    let value = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 1));
    let native_context = DirectHandle_Context::new_NativeContext(Isolate::native_context(isolate));
    let script_contexts = DirectHandle_ScriptContextTable::new(
        Context::script_context_table(native_context.op_arrow().op_arrow().op_arrow()),
        isolate,
    );
    let mut lookup_result = rt::room!(VariableLookupResult);
    let found =
        ScriptContextTable::Lookup(script_contexts.op_arrow().op_arrow().op_arrow(), name, &raw mut lookup_result);
    rt::check!(found, V8_Fatal, c"found");
    let script_context = DirectHandle_Context::new_Tagged_Context_Isolate_ptr(
        ScriptContextTable::get(script_contexts.op_arrow().op_arrow().op_arrow(), lookup_result.context_index),
        isolate,
    );
    if lookup_result.mode == variable_mode::kConst {
        Context::SetNoCell(
            script_context.op_arrow().op_arrow().op_arrow(),
            lookup_result.slot_index,
            value.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
    } else {
        Context::Set(script_context, lookup_result.slot_index, value, isolate);
    }
    value.op_deref()
}
