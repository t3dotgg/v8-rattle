// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-scopes.cc

use crate::include::v8_maybe::{Maybe, kNullMaybe, v8_Just_T_148_b0ff5, v8_Nothing_135_f3b17};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__vector::vector::vector_Tagged_SharedFunctionInfo;
use crate::opaque::HeapObjectSizeTag;
use crate::src::base::flags::Flags;
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_T_424_52daf};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::base_Vector_d161b;
use crate::src::common::assert_scope::internal_PerThreadAssertScopeEmpty_a2f5d;
use crate::src::common::globals::{
    AllocationHint, InitializationFlag, IsLexicalVariableMode, LanguageMode, ShouldThrow, VariableMode,
    allocation_type, is_strict, kDontThrow, kNeedsInitialization, kNotAssigned, kThrowOnError, language_mode,
    new_js_object_type, store_origin, variable_mode,
};
use crate::src::common::message_template::message_template;
use crate::src::deoptimizer::translated_state::{
    TranslatedFrame, TranslatedFrame_iterator, TranslatedState, TranslatedValue,
};
use crate::src::execution::arguments::Arguments;
use crate::src::execution::frames::{
    CommonFrameWithJSLinkage, JavaScriptFrame, JavaScriptFrame_vtable, JavaScriptStackFrameIterator, StackFrame,
};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{
    DirectHandle, DirectHandleVector, Handle, HandleScope, internal_direct_handle_T_Isolate_ptr_140_6c2a3,
    internal_handle_T_Isolate_ptr_72_3c72b,
};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::{Factory, Factory_JSFunctionBuilder, array_storage_allocation_mode};
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap_write_barrier::WriteBarrierModeScope;
use crate::src::interpreter::bytecode_flags_and_tokens::try_finally_continuation_token;
use crate::src::objects::arguments::SloppyArgumentsElements;
use crate::src::objects::casting::{
    internal_Cast_T_SourceLocation_520_cef79, internal_Cast_T_SourceLocation_520_d1ea1,
    internal_Cast_T_SourceLocation_520_d4b93, internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15,
    internal_Cast_Tagged_Object_SourceLocation_520_19179,
};
use crate::src::objects::cell::Cell;
use crate::src::objects::contexts::{
    Context, ContextLookupFlags, DONT_FOLLOW_CHAINS, FOLLOW_CHAINS, NativeContext, ScriptContextTable,
};
use crate::src::objects::dependent_code::DependentCode;
use crate::src::objects::elements_kind::PACKED_ELEMENTS;
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::feedback_vector::{ClosureFeedbackCellArray, FeedbackVector};
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase_FixedArray_Object, TaggedArrayBase_ebc1, kDefaultMode};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::function_kind::IsDerivedConstructor;
use crate::src::objects::heap_object::{
    HeapObject, IsContext, IsJSContextExtensionObject, IsJSGlobalObject, IsJSGlobalObject_Tagged_HeapObject,
    IsSourceTextModule, IsString,
};
use crate::src::objects::hole::TheHole;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_disposable_stack::{
    DisposeMethodCallType, DisposeMethodHint, JSDisposableStackBase, disposable_stack_state, dispose_method_call_type,
    dispose_method_hint,
};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSGlobalObject, JSObject, JSReceiver};
use crate::src::objects::lookup::LookupIterator;
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::object_predicates::IsSmi_Tagged_Object;
use crate::src::objects::objects::{Object, UPDATE_WRITE_BARRIER, enforce_define_semantics};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::oddball_predicates::{IsExceptionHole, IsNullOrUndefined, IsTdzHole, IsUndefined};
use crate::src::objects::property_details::{ABSENT, DONT_DELETE, DONT_ENUM, NONE, PropertyAttributes, READ_ONLY};
use crate::src::objects::scope_info::{ScopeInfo, VariableLookupResult};
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::source_text_module::SourceTextModule;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::{
    Tagged_HeapObject, Tagged_Object, Tagged_Union_Object_Hole, Tagged_Union_Smi_Hole, internal_Tagged_c3d49,
};
use crate::src::objects::union::JSAny;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::runtime::runtime_utils::{MakePair, ObjectPair};

pub unsafe fn Runtime_ThrowConstAssignError(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_ThrowConstAssignError(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ThrowConstAssignError(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let isolate_2 = isolate;
    Isolate::Throw(
        isolate_2,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewTypeError(Isolate::factory(isolate_2), message_template::kConstAssign)
                .internal_op_deref_const_a21ff()
                .base
                .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    )
}

pub unsafe fn Runtime_ThrowUsingAssignError(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_ThrowUsingAssignError(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ThrowUsingAssignError(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let isolate_2 = isolate;
    Isolate::Throw(
        isolate_2,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewTypeError(Isolate::factory(isolate_2), message_template::kUsingAssign)
                .internal_op_deref_const_a21ff()
                .base
                .base,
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
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_ThrowAwaitUsingAssignError(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ThrowAwaitUsingAssignError(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let isolate_2 = isolate;
    Isolate::Throw(
        isolate_2,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewTypeError(Isolate::factory(isolate_2), message_template::kAwaitUsingAssign)
                .internal_op_deref_const_a21ff()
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
    name: Handle<String_>,
    redeclaration_type: RedeclarationType,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if redeclaration_type == redeclaration_type::kSyntaxError {
        let isolate_2 = isolate;
        Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewSyntaxError_Handle_String_(
                    Isolate::factory(isolate_2),
                    message_template::kVarRedeclaration,
                    name,
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        )
    } else {
        let isolate_3 = isolate;
        Isolate::Throw(
            isolate_3,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                    Isolate::factory(isolate_3),
                    message_template::kVarRedeclaration,
                    name,
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        )
    }
}

/// May throw a RedeclarationError.
pub unsafe fn DeclareGlobal(
    isolate: *mut Isolate,
    global: DirectHandle<JSGlobalObject>,
    name: Handle<String_>,
    value: Handle<Object>,
    mut attr: PropertyAttributes,
    is_var: bool,
    redeclaration_type: RedeclarationType,
) -> Tagged_Object {
    let script_contexts = DirectHandle::<ScriptContextTable>::internal_new_T_Isolate_ptr_439a9(
        Context::script_context_table(
            JSGlobalObject::native_context(global.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow()
                as *const Context,
        ),
        isolate,
    );
    let mut lookup = rt::room!(VariableLookupResult);
    if ScriptContextTable::Lookup(
        script_contexts.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        DirectHandle::<String_>::internal_new_T_674_f08ef(name),
        &raw mut lookup,
    ) && IsLexicalVariableMode(lookup.mode)
    {
        // https://tc39.es/ecma262/#sec-globaldeclarationinstantiation 6.a:
        // If envRec.HasLexicalDeclaration(name) is true, throw a SyntaxError
        // exception.
        return ThrowRedeclarationError(isolate, name, redeclaration_type::kSyntaxError);
    }
    // Do the lookup own properties only, see ES5 erratum.
    let mut lookup_config = LookupIterator::OWN_SKIP_INTERCEPTOR;
    if !is_var {
        // For function declarations, use the interceptor on the declaration. For
        // non-functions, use it only on initialization.
        lookup_config = LookupIterator::OWN;
    }
    rt::local!(it, LookupIterator);
    LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_8d631(
        it,
        isolate,
        DirectHandle::<JSAny>::new_T_669::<JSGlobalObject>(global),
        DirectHandle::<Name>::internal_new_T_674_84c5b::<String_>(name),
        DirectHandle::<JSAny>::new_T_669::<JSGlobalObject>(global),
        lookup_config,
    );
    let maybe = JSReceiver::GetPropertyAttributes(it);
    if maybe.v8_IsNothing_const_179c1() {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    if LookupIterator::IsFound(it) {
        let old_attributes = Maybe::<u32>::v8_FromJust_const_fc48b(&raw const maybe);
        // The name was declared before; check for conflicting re-declarations.

        // Skip var re-declarations.
        if is_var {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
            );
        }
        if (old_attributes & DONT_DELETE) != 0 {
            // Only allow reconfiguring globals to functions in user code (no
            // natives, which are marked as read-only).
            // Check whether we can reconfigure the existing property into a
            // function.
            if (old_attributes & READ_ONLY) as i32 != 0
                || (old_attributes & DONT_ENUM) as i32 != 0
                || LookupIterator::state(it) == LookupIterator::ACCESSOR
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
        if LookupIterator::state(it) == LookupIterator::ACCESSOR {
            LookupIterator::Delete(it);
        }
    }
    if !is_var {
        LookupIterator::Restart(it);
    }
    // Define or redefine own property.
    let isolate_2 = isolate;
    if JSObject::DefineOwnPropertyIgnoreAttributes_Object_Handle(
        it,
        value,
        attr,
        JSObject::DONT_FORCE_FIELD,
        enforce_define_semantics::kSet,
    )
    .IsEmpty()
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_DeclareModuleExports(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_DeclareModuleExports(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_DeclareModuleExports(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let declarations = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(args.at::<FixedArray>(0));
    let closure = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(args.at::<JSFunction>(1));
    let closure_feedback_cell_array = DirectHandle::<ClosureFeedbackCellArray>::internal_new_T_Isolate_ptr_439a9(
        if JSFunction::has_feedback_vector(closure.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            FeedbackVector::closure_feedback_cell_array(
                JSFunction::feedback_vector(closure.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
            )
        } else {
            JSFunction::closure_feedback_cell_array(closure.op_arrow().internal_op_arrow_const_e867b().op_arrow())
        },
        isolate,
    );
    let context = DirectHandle::<Context>::internal_new_T_Isolate_ptr_439a9(Isolate::context(isolate), isolate);
    let exports = DirectHandle::<FixedArray>::internal_new_T_Isolate_ptr_439a9(
        SourceTextModule::regular_exports(
            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<SourceTextModule>(
                Context::extension(context.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
        ),
        isolate,
    );
    let length = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
        declarations.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
    ));
    let for_with_handle_isolate = isolate;
    let mut i: u32 = 0;
    let mut should_exit = i >= length;
    let mut for_with_handle_limit = i.wrapping_add(1024);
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
                let decl = TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                    declarations.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *const TaggedArrayBase_FixedArray_Object,
                    i,
                );
                let mut value = Tagged_Object::new();
                let index: i32;
                if IsSmi_Tagged_Object(decl) {
                    index = Smi::ToInt(decl);
                    Tagged_Object::op_assign(
                        &raw mut value,
                        ReadOnlyRoots::new_Isolate_ptr(isolate).tdz_hole_value().base.base.base,
                    );
                } else {
                    let sfi = DirectHandle::<SharedFunctionInfo>::internal_new_T_Isolate_ptr_439a9(
                        internal_Cast_Tagged_Object_SourceLocation_520_19179::<SharedFunctionInfo>(
                            TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                                declarations.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                                    as *const TaggedArrayBase_FixedArray_Object,
                                i,
                            ),
                            SourceLocation::CurrentIfDebug(),
                        ),
                        isolate,
                    );
                    i = i.wrapping_add(1);
                    let feedback_index = Smi::ToInt(TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                        declarations.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                            as *const TaggedArrayBase_FixedArray_Object,
                        i,
                    ));
                    i = i.wrapping_add(1);
                    index = Smi::ToInt(TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                        declarations.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                            as *const TaggedArrayBase_FixedArray_Object,
                        i,
                    ));
                    let feedback_cell = DirectHandle::<FeedbackCell>::internal_new_T_Isolate_ptr_439a9(
                        TaggedArrayBase_ebc1::internal_get_u32_const_9340b(
                            closure_feedback_cell_array.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                                as *const TaggedArrayBase_ebc1,
                            feedback_index as u32,
                        ),
                        isolate,
                    );
                    {
                        rt::local!(t_1, Factory_JSFunctionBuilder);
                        Factory_JSFunctionBuilder::ctor(t_1, isolate, sfi, context);
                        Tagged_Object::op_assign(
                            &raw mut value,
                            Factory_JSFunctionBuilder::Build(Factory_JSFunctionBuilder::set_feedback_cell(
                                t_1,
                                feedback_cell,
                            ))
                            .internal_op_deref_const_a21ff()
                            .base
                            .base,
                        );
                    }
                }
                Cell::set_value(
                    internal_Cast_Tagged_Object_SourceLocation_520_19179::<Cell>(
                        TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                            exports.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                                as *const TaggedArrayBase_FixedArray_Object,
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
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_DeclareGlobals(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_DeclareGlobals(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let declarations = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(args.at::<FixedArray>(0));
    let closure = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(args.at::<JSFunction>(1));
    let global = DirectHandle::<JSGlobalObject>::internal_new_T_674_f08ef(Isolate::global_object(isolate));
    let context = DirectHandle::<Context>::internal_new_T_Isolate_ptr_439a9(Isolate::context(isolate), isolate);
    let closure_feedback_cell_array = DirectHandle::<ClosureFeedbackCellArray>::internal_new_T_Isolate_ptr_439a9(
        if JSFunction::has_feedback_vector(closure.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            FeedbackVector::closure_feedback_cell_array(
                JSFunction::feedback_vector(closure.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
            )
        } else {
            JSFunction::closure_feedback_cell_array(closure.op_arrow().internal_op_arrow_const_e867b().op_arrow())
        },
        isolate,
    );
    // Traverse the name/value pairs and set the properties.
    let length = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
        declarations.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
    ));
    let for_with_handle_isolate = isolate;
    let mut i: u32 = 0;
    let mut should_exit = i >= length;
    let mut for_with_handle_limit = i.wrapping_add(1024);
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
                let decl = Handle::<Object>::new_Tagged_Object_Isolate_ptr(
                    TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                        declarations.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                            as *const TaggedArrayBase_FixedArray_Object,
                        i,
                    ),
                    isolate,
                );
                let is_var = IsString(decl.internal_op_deref_const_2e33d());
                let name: Handle<String_>;
                let value: Handle<Object>;
                if is_var {
                    name = internal_Cast_T_SourceLocation_520_d4b93::<Object, String_>(
                        decl,
                        SourceLocation::CurrentIfDebug(),
                    );
                    value = Handle::<Object>::new_T_172::<Undefined>(
                        FactoryBase::<Factory>::internal_undefined_value_cd139(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>
                        ),
                    );
                } else {
                    let sfi = DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(
                        internal_Cast_T_SourceLocation_520_d4b93::<Object, SharedFunctionInfo>(
                            decl,
                            SourceLocation::CurrentIfDebug(),
                        ),
                    );
                    name = internal_handle_T_Isolate_ptr_72_3c72b::<String_>(
                        SharedFunctionInfo::Name(sfi.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                        isolate,
                    );
                    i = i.wrapping_add(1);
                    let index = Smi::ToInt(TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                        declarations.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                            as *const TaggedArrayBase_FixedArray_Object,
                        i,
                    ));
                    let feedback_cell = DirectHandle::<FeedbackCell>::internal_new_T_Isolate_ptr_439a9(
                        TaggedArrayBase_ebc1::internal_get_u32_const_9340b(
                            closure_feedback_cell_array.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                                as *const TaggedArrayBase_ebc1,
                            index as u32,
                        ),
                        isolate,
                    );
                    {
                        rt::local!(t_1, Factory_JSFunctionBuilder);
                        Factory_JSFunctionBuilder::ctor(t_1, isolate, sfi, context);
                        value = Handle::<Object>::new_T_172::<JSFunction>(Factory_JSFunctionBuilder::Build(
                            Factory_JSFunctionBuilder::set_feedback_cell(t_1, feedback_cell),
                        ));
                    }
                }
                // Compute the property attributes. According to ECMA-262,
                // the property must be non-configurable except in eval.
                let script = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Script>(
                    SharedFunctionInfo::script(
                        JSFunction::shared(closure.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
                    ),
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
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_InitializeDisposableStack(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_InitializeDisposableStack(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let disposable_stack = Factory::NewJSDisposableStackBase(Isolate::factory(isolate));
    JSDisposableStackBase::InitializeJSDisposableStackBase(isolate, disposable_stack);
    Tagged_Object::new_TaggedImpl_1_usize(disposable_stack.internal_op_deref_const_6bcd5().base.base)
}

pub unsafe fn AddToDisposableStack(
    isolate: *mut Isolate,
    stack: DirectHandle<JSDisposableStackBase>,
    value: DirectHandle<JSAny>,
    type_: DisposeMethodCallType,
    hint: DisposeMethodHint,
) -> Maybe<bool> {
    let mut method = DirectHandle::<Object>::new();
    if !JSDisposableStackBase::CheckValueAndGetDisposeMethod(isolate, value, hint)
        .internal_To_T_const_289_0bbc7(&raw mut method)
    {
        return Maybe::<bool>::v8_new_NullMaybeType_ee4c0(kNullMaybe);
    }
    // Return the DisposableResource Record { [[ResourceValue]]: V, [[Hint]]:
    // hint, [[DisposeMethod]]: method }.
    JSDisposableStackBase::Add(isolate, stack, DirectHandle::<Object>::new_T_669::<JSAny>(value), method, type_, hint);
    v8_Just_T_148_b0ff5::<bool>(true)
}

pub unsafe fn Runtime_AddDisposableValue(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_AddDisposableValue(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_AddDisposableValue(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let stack = DirectHandle::<JSDisposableStackBase>::internal_new_T_674_f08ef(args.at::<JSDisposableStackBase>(0));
    let value = DirectHandle::<JSAny>::internal_new_T_674_f08ef(args.at::<JSAny>(1));
    // a. If V is either null or undefined and hint is sync-dispose, return
    // unused.
    if !IsNullOrUndefined(value.internal_op_deref_const_8c205().base) {
        if AddToDisposableStack(
            isolate,
            stack,
            value,
            dispose_method_call_type::kValueIsReceiver,
            dispose_method_hint::kSyncDispose,
        )
        .v8_IsEmpty_const_ccf13()
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
            );
        }
    }
    value.internal_op_deref_const_8c205().base
}

pub unsafe fn Runtime_AddAsyncDisposableValue(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_AddAsyncDisposableValue(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_AddAsyncDisposableValue(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let stack = DirectHandle::<JSDisposableStackBase>::internal_new_T_674_f08ef(args.at::<JSDisposableStackBase>(0));
    let value = DirectHandle::<JSAny>::internal_new_T_674_f08ef(args.at::<JSAny>(1));
    // CreateDisposableResource
    // 1. If method is not present, then
    //   a. If V is either null or undefined, then
    //     i. Set V to undefined.
    //     ii. Set method to undefined.
    if AddToDisposableStack(
        isolate,
        stack,
        if IsNullOrUndefined(value.internal_op_deref_const_8c205().base) {
            DirectHandle::<JSAny>::internal_new_T_674_84c5b::<Undefined>(
                FactoryBase::<Factory>::internal_undefined_value_cd139(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            )
        } else {
            value
        },
        dispose_method_call_type::kValueIsReceiver,
        dispose_method_hint::kAsyncDispose,
    )
    .v8_IsEmpty_const_ccf13()
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    value.internal_op_deref_const_8c205().base
}

pub unsafe fn Runtime_DisposeDisposableStack(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_DisposeDisposableStack(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_DisposeDisposableStack(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let disposable_stack =
        DirectHandle::<JSDisposableStackBase>::internal_new_T_674_f08ef(args.at::<JSDisposableStackBase>(0));
    let continuation_token = DirectHandle::<Smi>::internal_new_T_674_f08ef(args.at::<Smi>(1));
    let continuation_error = args.at::<Object>(2);
    let continuation_message = args.at::<Object>(3);
    let has_await_using = DirectHandle::<Smi>::internal_new_T_674_f08ef(args.at::<Smi>(4));
    // If state is not kDisposed, then the disposing of the resources has
    // not started yet. So, if the continuation token is kRethrow we need
    // to set error and error message on the disposable stack.
    if JSDisposableStackBase::state(disposable_stack.op_arrow().internal_op_arrow_const_e867b().op_arrow())
        != disposable_stack_state::kDisposed
        && continuation_token
            .internal_op_deref_const_d0b72()
            .base
            .op_eq::<1>(Smi::FromInt(try_finally_continuation_token::kRethrowToken).base)
    {
        JSDisposableStackBase::set_error(
            disposable_stack.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Tagged_Union_Object_Hole::internal_new_Object_Tagged_Object_674_f1b41(
                continuation_error.internal_op_deref_const_2e33d(),
            ),
            UPDATE_WRITE_BARRIER,
        );
        JSDisposableStackBase::set_error_message(
            disposable_stack.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Tagged_Union_Object_Hole::internal_new_Object_Tagged_Object_674_f1b41(
                continuation_message.internal_op_deref_const_2e33d(),
            ),
            UPDATE_WRITE_BARRIER,
        );
    }
    JSDisposableStackBase::set_state(
        disposable_stack.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        disposable_stack_state::kDisposed,
    );
    let mut result = DirectHandle::<Object>::new();
    let isolate_2 = isolate;
    if !JSDisposableStackBase::DisposeResources(
        isolate,
        disposable_stack,
        Smi::ToInt(Tagged_Object::new_TaggedImpl_1_usize(has_await_using.internal_op_deref_const_d0b72().base)),
    )
    .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    result.internal_op_deref_const_1a7e3()
}

pub unsafe fn Runtime_HandleExceptionsInDisposeDisposableStack(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_HandleExceptionsInDisposeDisposableStack(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_HandleExceptionsInDisposeDisposableStack(
    args: Arguments<0>,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let disposable_stack =
        DirectHandle::<JSDisposableStackBase>::internal_new_T_674_f08ef(args.at::<JSDisposableStackBase>(0));
    let exception = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(1));
    let message = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(2));
    if !Isolate::is_catchable_by_javascript(isolate, exception.internal_op_deref_const_1a7e3()) {
        return Isolate::Throw(
            isolate,
            exception.internal_op_deref_const_1a7e3(),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    JSDisposableStackBase::HandleErrorInDisposal(isolate, disposable_stack, exception, message);
    Tagged_Object::new_TaggedImpl_1_usize(disposable_stack.internal_op_deref_const_6bcd5().base.base)
}

pub unsafe fn DeclareEvalHelper(isolate: *mut Isolate, name: Handle<String_>, value: Handle<Object>) -> Tagged_Object {
    // Declarations are always made in a function, native, eval, or script
    // context, or a declaration block scope. Since this is called from eval, the
    // context passed is the context of the caller, which may be some nested
    // context and not the declaration context.
    let context = Handle::<Context>::internal_new_T_Isolate_ptr_8d6f3(
        Context::declaration_context(Isolate::context(isolate).op_arrow()),
        isolate,
    );
    // Regular JS inside a module is always strict, so direct sloppy eval can
    // only reach a ModuleContext via debug-evaluate. Module contexts cannot be
    // extended (their extension slot holds the SourceTextModule), so disallow
    // hoisting var/function declarations into them altogether.
    if Context::IsModuleContext(context.internal_op_arrow_const_e867b().op_arrow()) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewEvalError_Handle_String_(
                    Isolate::factory(isolate_2),
                    message_template::kVarNotAllowedInEvalScope,
                    name,
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let is_var = IsUndefined(value.internal_op_deref_const_2e33d());
    let mut index: i32 = 0;
    let mut attributes: PropertyAttributes = 0;
    let mut init_flag: InitializationFlag = 0;
    let mut mode: VariableMode = 0;
    let holder = DirectHandle::<Object>::internal_new_T_674_f08ef(Context::Lookup(
        context,
        name,
        DONT_FOLLOW_CHAINS,
        &raw mut index,
        &raw mut attributes,
        &raw mut init_flag,
        &raw mut mode,
        std::ptr::null_mut::<bool>(),
    ));
    if attributes != ABSENT && IsJSGlobalObject(holder.internal_op_deref_const_1a7e3()) {
        // https://tc39.es/ecma262/#sec-evaldeclarationinstantiation 8.a.iv.1.b:
        // If fnDefinable is false, throw a TypeError exception.
        return DeclareGlobal(
            isolate,
            internal_Cast_T_SourceLocation_520_cef79::<Object, JSGlobalObject>(
                holder,
                SourceLocation::CurrentIfDebug(),
            ),
            name,
            value,
            NONE,
            is_var,
            redeclaration_type::kTypeError,
        );
    }
    if Context::has_extension(context.internal_op_arrow_const_e867b().op_arrow())
        && IsJSGlobalObject_Tagged_HeapObject(Context::extension(context.internal_op_arrow_const_e867b().op_arrow()))
    {
        let global = DirectHandle::<JSGlobalObject>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<JSGlobalObject>(
                Context::extension(context.internal_op_arrow_const_e867b().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        return DeclareGlobal(isolate, global, name, value, NONE, is_var, redeclaration_type::kTypeError);
    } else if Context::IsScriptContext(context.internal_op_arrow_const_e867b().op_arrow()) {
        let global = DirectHandle::<JSGlobalObject>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_T_SourceLocation_520_d1ea1::<JSGlobalObject, JSGlobalObject>(
                Context::global_object(context.internal_op_arrow_const_e867b().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        return DeclareGlobal(isolate, global, name, value, NONE, is_var, redeclaration_type::kTypeError);
    }
    let object: DirectHandle<JSObject>;
    if attributes != ABSENT {
        // For regular sloppy eval, conflicts with lexical bindings (and with the
        // implicit `arguments` binding in a non-simple parameter scope) are caught
        // at parse time by DeclarationScope::CheckConflictingVarDeclarations.
        // During debug-evaluate, deserializing a DebugEvaluateContext creates a
        // DeclarationScope that stops that check before reaching enclosing
        // contexts, so we can encounter lexical/read-only bindings here.
        if IsLexicalVariableMode(mode)
            || (attributes & READ_ONLY) != 0
            || (index != Context::kNotFound
                && Context::IsFunctionContext(context.internal_op_arrow_const_e867b().op_arrow())
                && !ScopeInfo::HasSimpleParameters(
                    Context::scope_info(context.internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
                ))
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
                DirectHandle::<Context>::internal_new_T_674_f08ef(context),
                index,
                DirectHandle::<Object>::internal_new_T_674_f08ef(value),
                isolate,
            );
            let scope_info = Context::scope_info(context.internal_op_arrow_const_e867b().op_arrow());
            let var_index = index.wrapping_sub(ScopeInfo::ContextHeaderLength(scope_info.op_arrow()));
            if ScopeInfo::ContextLocalMaybeAssignedFlag(scope_info.op_arrow(), var_index) == kNotAssigned {
                // Debug-evaluate can overwrite a context slot that was statically
                // marked kNotAssigned when the enclosing scope was parsed.
                Isolate::MarkContextSlotNotAssignedIsUnreliable(isolate);
            }
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
            );
        }
        object = internal_Cast_T_SourceLocation_520_cef79::<Object, JSObject>(holder, SourceLocation::CurrentIfDebug());
    } else if Context::has_extension(context.internal_op_arrow_const_e867b().op_arrow()) {
        object = internal_direct_handle_T_Isolate_ptr_140_6c2a3::<JSObject>(
            Context::extension_object(context.internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        );
    } else if ScopeInfo::HasContextExtensionSlot(
        Context::scope_info(context.internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
    ) {
        // Sloppy varblock and function contexts might not have an extension object
        // yet. Sloppy eval will never have an extension object, as vars are hoisted
        // out, and lets are known statically.
        object = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObject(
            Isolate::factory(isolate),
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::context_extension_function(isolate)),
            allocation_type::kYoung,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        Context::set_extension(
            context.internal_op_arrow_const_e867b().op_arrow(),
            object.internal_op_deref_const_6bcd5().base,
            UPDATE_WRITE_BARRIER,
        );
        let scope_info = Context::scope_info(context.internal_op_arrow_const_e867b().op_arrow());
        if !ScopeInfo::SomeContextHasExtension(scope_info.op_arrow()) {
            ScopeInfo::mark_some_context_has_extension(scope_info.op_arrow());
            DependentCode::DeoptimizeDependencyGroups_ScopeInfo(
                isolate,
                scope_info,
                Flags::<u32, u32>::base_new_T_a7beb(DependentCode::kEmptyContextExtensionGroup),
            );
        }
    } else {
        let isolate_3 = isolate;
        return Isolate::Throw(
            isolate_3,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewEvalError_Handle_String_(
                    Isolate::factory(isolate_3),
                    message_template::kVarNotAllowedInEvalScope,
                    name,
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let isolate_4 = isolate;
    if JSObject::SetOwnPropertyIgnoreAttributes(
        object,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<String_>(name),
        DirectHandle::<Object>::internal_new_T_674_f08ef(value),
        NONE,
    )
    .IsEmpty()
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_4).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_DeclareEvalFunction(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_DeclareEvalFunction(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_DeclareEvalFunction(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let name = args.at::<String_>(0);
    let value = args.at::<Object>(1);
    DeclareEvalHelper(isolate, name, value)
}

pub unsafe fn Runtime_DeclareEvalVar(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_DeclareEvalVar(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_DeclareEvalVar(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let name = args.at::<String_>(0);
    DeclareEvalHelper(
        isolate,
        name,
        Handle::<Object>::new_T_172::<Undefined>(FactoryBase::<Factory>::internal_undefined_value_cd139(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
    )
}

/// Find the arguments of the JavaScript function invocation that called
/// into C++ code. Collect these in a newly allocated array of handles.
pub unsafe fn GetCallerArguments(ret: *mut DirectHandleVector<Object>, isolate: *mut Isolate) {
    // Find frame containing arguments passed to the caller.
    rt::local!(it, JavaScriptStackFrameIterator);
    JavaScriptStackFrameIterator::ctor(it, isolate);
    let frame = JavaScriptStackFrameIterator::frame(it);
    let mut functions = vector_Tagged_SharedFunctionInfo::new();
    let _functions = rt::guard(&raw mut functions);
    ((**(frame as *const *const JavaScriptFrame_vtable)).GetFunctions)(frame, &raw mut functions);
    if vector_Tagged_SharedFunctionInfo::size(&raw const functions) > 1 {
        let inlined_jsframe_index =
            (vector_Tagged_SharedFunctionInfo::size(&raw const functions) as i32).wrapping_sub(1);
        rt::local!(translated_values, TranslatedState);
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
        DirectHandleVector::<Object>::ctor_Isolate_ptr(ret, isolate, argument_count as usize);
        let _param_data = rt::guard(ret);
        let mut should_deoptimize = false;
        let mut i: i32 = 0;
        while i < argument_count {
            // If we materialize any object, we should deoptimize the frame because we
            // might alias an object that was eliminated by escape analysis.
            should_deoptimize = should_deoptimize
                || TranslatedValue::IsMaterializedObject(TranslatedFrame_iterator::op_arrow(&raw mut iter));
            let value = DirectHandle::<Object>::internal_new_T_674_f08ef(TranslatedValue::GetValue(
                TranslatedFrame_iterator::op_arrow(&raw mut iter),
            ));
            *DirectHandleVector::<Object>::op_index(ret, i as usize) = value;
            TranslatedFrame_iterator::op_post_inc(&raw mut iter, 0);
            i = i.wrapping_add(1);
        }
        if should_deoptimize {
            TranslatedState::StoreMaterializedValuesAndDeopt(translated_values, frame);
        }
        core::mem::forget(_param_data);
    } else {
        let args_count: u32 = JavaScriptFrame::GetActualArgumentCount(frame);
        DirectHandleVector::<Object>::ctor_Isolate_ptr(ret, isolate, args_count as usize);
        let _param_data_2 = rt::guard(ret);
        for i in 0..args_count {
            let val = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
                CommonFrameWithJSLinkage::GetParameter(frame as *const CommonFrameWithJSLinkage, i as i32),
                isolate,
            );
            *DirectHandleVector::<Object>::op_index(ret, i as usize) = val;
        }
        core::mem::forget(_param_data_2);
    }
}

pub unsafe fn NewSloppyArguments_HandleArguments(
    isolate: *mut Isolate,
    callee: DirectHandle<JSFunction>,
    mut parameters: HandleArguments,
    argument_count: u32,
) -> DirectHandle<JSObject> {
    rt::check!(
        !IsDerivedConstructor(SharedFunctionInfo::kind(
            JSFunction::shared(callee.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow()
        )),
        V8_Fatal,
        c"!IsDerivedConstructor(callee->shared()->kind())"
    );
    rt::check!(
        SharedFunctionInfo::has_simple_parameters(
            JSFunction::shared(callee.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow()
        ),
        V8_Fatal,
        c"callee->shared()->has_simple_parameters()"
    );
    let result = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewSloppyArgumentsObject(
        Isolate::factory(isolate),
        callee,
        argument_count as i32,
    ));
    // Allocate the elements if needed.
    let parameter_count = SharedFunctionInfo::internal_formal_parameter_count_without_receiver(
        JSFunction::shared(callee.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
    ) as u32;
    if argument_count > 0 {
        if parameter_count > 0 {
            let mapped_count = argument_count.min(parameter_count);
            // Store the context and the arguments array at the beginning of the
            // parameter map.
            let context = DirectHandle::<Context>::internal_new_T_Isolate_ptr_439a9(Isolate::context(isolate), isolate);
            let arguments = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
                FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    argument_count,
                    allocation_type::kYoung,
                    AllocationHint::new(),
                ),
            );
            let parameter_map = FactoryBase::<Factory>::internal_NewSloppyArgumentsElements_u32_DirectHandle_Context_DirectHandle_FixedArra_ef94e(Isolate::factory(isolate) as *mut FactoryBase<Factory>, mapped_count, context, arguments, allocation_type::kYoung);
            let aliased_map = Context::fast_aliased_arguments_map(
                Isolate::native_context(isolate).internal_op_arrow_const_e867b().op_arrow() as *const Context,
            );
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
                Map::instance_size(aliased_map.op_arrow()),
                Map::instance_size(
                    HeapObject::map(result.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                        .op_arrow(),
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"aliased_map->instance_size() == result->map()->instance_size()");
            HeapObject::set_map(
                result.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut HeapObject,
                isolate,
                aliased_map,
            );
            JSObject::set_elements(
                result.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                internal_Tagged_c3d49::<FixedArrayBase, Tagged_HeapObject>::internal_new_T_768_2b277::<
                    SloppyArgumentsElements,
                >(parameter_map.internal_op_deref_const_6bcd5()),
                UPDATE_WRITE_BARRIER,
            );
            // Loop over the actual parameters backwards.
            let mut index = argument_count.wrapping_sub(1);
            while index >= mapped_count {
                // These go directly in the arguments array and have no
                // corresponding slot in the parameter map.
                TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                    arguments.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *mut TaggedArrayBase_FixedArray_Object,
                    index,
                    HandleArguments::op_index(&raw mut parameters, index as i32),
                    kDefaultMode,
                );
                index = index.wrapping_sub(1);
            }
            let scope_info = DirectHandle::<ScopeInfo>::internal_new_T_Isolate_ptr_439a9(
                SharedFunctionInfo::scope_info(
                    JSFunction::shared(callee.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
                ),
                isolate,
            );
            // First mark all mappable slots as unmapped and copy the values into the
            // arguments object.
            for i in 0..mapped_count {
                TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                    arguments.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *mut TaggedArrayBase_FixedArray_Object,
                    i,
                    HandleArguments::op_index(&raw mut parameters, i as i32),
                    kDefaultMode,
                );
                SloppyArgumentsElements::set_mapped_entries(
                    parameter_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    i,
                    Tagged_Union_Smi_Hole::internal_new_T_674_97d97::<TheHole>(
                        FactoryBase::<Factory>::internal_the_hole_value_53af7(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>
                        )
                        .internal_op_deref_const_a21ff(),
                    ),
                );
            }
            // Walk all context slots to find context allocated parameters. Mark each
            // found parameter as mapped.
            let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
            let mut i: i32 = 0;
            while i < ScopeInfo::ContextLocalCount(scope_info.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
                'next: {
                    if !ScopeInfo::ContextLocalIsParameter(
                        scope_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                        i,
                    ) {
                        break 'next;
                    }
                    let parameter = ScopeInfo::ContextLocalParameterNumber(
                        scope_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                        i,
                    );
                    if parameter >= mapped_count {
                        break 'next;
                    }
                    FixedArray::set_the_hole_ReadOnlyRoots(
                        arguments.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                        roots,
                        parameter,
                    );
                    let slot = Smi::FromInt(
                        ScopeInfo::ContextHeaderLength(
                            scope_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                        )
                        .wrapping_add(i),
                    );
                    SloppyArgumentsElements::set_mapped_entries(
                        parameter_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                        parameter,
                        Tagged_Union_Smi_Hole::internal_new_Tagged_Smi_674_36c61(slot),
                    );
                }
                i = i.wrapping_add(1);
            }
        } else {
            // If there is no aliasing, the arguments object elements are not
            // special in any way.
            let elements = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
                FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    argument_count,
                    allocation_type::kYoung,
                    AllocationHint::new(),
                ),
            );
            JSObject::set_elements(
                result.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                internal_Tagged_c3d49::<FixedArrayBase, Tagged_HeapObject>::internal_new_T_768_2b277::<FixedArray>(
                    elements.internal_op_deref_const_6bcd5(),
                ),
                UPDATE_WRITE_BARRIER,
            );
            for i in 0..argument_count {
                TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                    elements.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *mut TaggedArrayBase_FixedArray_Object,
                    i,
                    HandleArguments::op_index(&raw mut parameters, i as i32),
                    kDefaultMode,
                );
            }
        }
    }
    result
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HandleArguments {
    pub array_: base_Vector_d161b<DirectHandle<Object>>,
}

impl HandleArguments {
    /// If direct handles are enabled, it is the responsibility of the caller to
    /// ensure that the memory pointed to by `array` is scanned during CSS, e.g.,
    /// it comes from a `DirectHandleVector<Object>`.
    #[inline]
    pub unsafe fn new(array: base_Vector_d161b<DirectHandle<Object>>) -> Self { Self { array_: array } }

    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: i32) -> Tagged_Object {
        (*(*this).array_.op_index(index as usize)).internal_op_deref_const_1a7e3()
    }
}

pub unsafe fn Runtime_NewSloppyArguments(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_NewSloppyArguments(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_NewSloppyArguments(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let callee = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(args.at::<JSFunction>(0));
    // This generic runtime function can also be used when the caller has been
    // inlined, we use the slow but accurate {GetCallerArguments}.
    rt::local!(arguments, DirectHandleVector<Object>);
    GetCallerArguments(arguments, isolate);
    let _arguments = rt::guard(arguments);
    let argument_getter = HandleArguments::new(base_Vector_d161b::<DirectHandle<Object>>::new_T_usize(
        DirectHandleVector::<Object>::data(arguments),
        DirectHandleVector::<Object>::size(arguments),
    ));
    Tagged_Object::new_TaggedImpl_1_usize(
        NewSloppyArguments_HandleArguments(
            isolate,
            callee,
            argument_getter,
            DirectHandleVector::<Object>::size(arguments) as u32,
        )
        .internal_op_deref_const_6bcd5()
        .base
        .base,
    )
}

pub unsafe fn Runtime_NewStrictArguments(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_NewStrictArguments(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_NewStrictArguments(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let callee = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(args.at::<JSFunction>(0));
    // This generic runtime function can also be used when the caller has been
    // inlined, we use the slow but accurate {GetCallerArguments}.
    rt::local!(arguments, DirectHandleVector<Object>);
    GetCallerArguments(arguments, isolate);
    let _arguments = rt::guard(arguments);
    let argument_count = DirectHandleVector::<Object>::size(arguments) as i32;
    let result = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewArgumentsObject(
        Isolate::factory(isolate),
        callee,
        argument_count,
    ));
    if argument_count != 0 {
        let array = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                argument_count as u32,
                allocation_type::kYoung,
                AllocationHint::new(),
            ),
        );
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        let mut mode = rt::room!(WriteBarrierModeScope);
        HeapObject::GetWriteBarrierMode(
            &raw mut mode,
            array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut HeapObject,
            no_gc,
        );
        let _mode = rt::guard(&raw mut mode);
        for i in 0..argument_count {
            TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                i as u32,
                (*DirectHandleVector::<Object>::op_index(arguments, i as usize)).internal_op_deref_const_1a7e3(),
                WriteBarrierModeScope::op_deref(&raw mut mode),
            );
        }
        JSObject::set_elements(
            result.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            internal_Tagged_c3d49::<FixedArrayBase, Tagged_HeapObject>::internal_new_T_768_2b277::<FixedArray>(
                array.internal_op_deref_const_6bcd5(),
            ),
            UPDATE_WRITE_BARRIER,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

pub unsafe fn Runtime_NewRestParameter(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_NewRestParameter(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_NewRestParameter(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let callee = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(args.at::<JSFunction>(0));
    let start_index = SharedFunctionInfo::internal_formal_parameter_count_without_receiver(
        JSFunction::shared(callee.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
    ) as i32;
    // This generic runtime function can also be used when the caller has been
    // inlined, we use the slow but accurate {GetCallerArguments}.
    rt::local!(arguments, DirectHandleVector<Object>);
    GetCallerArguments(arguments, isolate);
    let _arguments = rt::guard(arguments);
    let argument_count = DirectHandleVector::<Object>::size(arguments) as i32;
    let num_elements = argument_count.wrapping_sub(start_index).max(0);
    let result = DirectHandle::<JSObject>::internal_new_T_674_84c5b::<JSArray>(Factory::NewJSArray_ElementsKind(
        Isolate::factory(isolate),
        PACKED_ELEMENTS,
        num_elements as u32,
        num_elements as u32,
        array_storage_allocation_mode::DONT_INITIALIZE_ARRAY_ELEMENTS,
        allocation_type::kYoung,
    ));
    if num_elements == 0 {
        return Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base);
    }
    {
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        let elements = internal_Cast_T_SourceLocation_520_d1ea1::<FixedArrayBase, FixedArray>(
            JSObject::elements(result.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            SourceLocation::CurrentIfDebug(),
        );
        let mut mode = rt::room!(WriteBarrierModeScope);
        HeapObject::GetWriteBarrierMode(&raw mut mode, elements.op_arrow() as *mut HeapObject, no_gc);
        let _mode = rt::guard(&raw mut mode);
        for i in 0..num_elements {
            TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                elements.op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                i as u32,
                (*DirectHandleVector::<Object>::op_index(arguments, i.wrapping_add(start_index) as usize))
                    .internal_op_deref_const_1a7e3(),
                WriteBarrierModeScope::op_deref(&raw mut mode),
            );
        }
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

pub unsafe fn Runtime_NewClosure(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_NewClosure(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_NewClosure(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let shared = DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(args.at::<SharedFunctionInfo>(0));
    let feedback_cell = DirectHandle::<FeedbackCell>::internal_new_T_674_f08ef(args.at::<FeedbackCell>(1));
    let context = DirectHandle::<Context>::internal_new_T_Isolate_ptr_439a9(Isolate::context(isolate), isolate);
    {
        rt::local!(t_1, Factory_JSFunctionBuilder);
        Factory_JSFunctionBuilder::ctor(t_1, isolate, shared, context);
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory_JSFunctionBuilder::Build(Factory_JSFunctionBuilder::set_allocation_type(
                Factory_JSFunctionBuilder::set_feedback_cell(t_1, feedback_cell),
                allocation_type::kYoung,
            ))
            .internal_op_deref_const_a21ff()
            .base
            .base,
        )
    }
}

pub unsafe fn Runtime_NewFunctionContext(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_NewFunctionContext(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_NewFunctionContext(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let scope_info = DirectHandle::<ScopeInfo>::internal_new_T_674_f08ef(args.at::<ScopeInfo>(0));
    let outer = DirectHandle::<Context>::internal_new_T_Isolate_ptr_439a9(Isolate::context(isolate), isolate);
    Tagged_Object::new_TaggedImpl_1_usize(
        Factory::NewFunctionContext(Isolate::factory(isolate), outer, scope_info)
            .internal_op_deref_const_6bcd5()
            .base
            .base,
    )
}

/// TODO(jgruber): Rename these functions to 'New...Context'.
pub unsafe fn Runtime_PushWithContext(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    // TODO(jgruber): Rename these functions to 'New...Context'.
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_PushWithContext(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_PushWithContext(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let extension_object = DirectHandle::<JSReceiver>::internal_new_T_674_f08ef(args.at::<JSReceiver>(0));
    let scope_info = DirectHandle::<ScopeInfo>::internal_new_T_674_f08ef(args.at::<ScopeInfo>(1));
    let current = DirectHandle::<Context>::internal_new_T_Isolate_ptr_439a9(Isolate::context(isolate), isolate);
    Tagged_Object::new_TaggedImpl_1_usize(
        Factory::NewWithContext(Isolate::factory(isolate), current, scope_info, extension_object)
            .internal_op_deref_const_a21ff()
            .base
            .base,
    )
}

/// TODO(jgruber): Rename these functions to 'New...Context'.
pub unsafe fn Runtime_PushCatchContext(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    // TODO(jgruber): Rename these functions to 'New...Context'.
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_PushCatchContext(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_PushCatchContext(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let thrown_object = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(0));
    let scope_info = DirectHandle::<ScopeInfo>::internal_new_T_674_f08ef(args.at::<ScopeInfo>(1));
    let current = DirectHandle::<Context>::internal_new_T_Isolate_ptr_439a9(Isolate::context(isolate), isolate);
    Tagged_Object::new_TaggedImpl_1_usize(
        Factory::NewCatchContext(Isolate::factory(isolate), current, scope_info, thrown_object)
            .internal_op_deref_const_6bcd5()
            .base
            .base,
    )
}

/// TODO(jgruber): Rename these functions to 'New...Context'.
pub unsafe fn Runtime_PushBlockContext(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    // TODO(jgruber): Rename these functions to 'New...Context'.
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_PushBlockContext(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_PushBlockContext(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let scope_info = DirectHandle::<ScopeInfo>::internal_new_T_674_f08ef(args.at::<ScopeInfo>(0));
    let current = DirectHandle::<Context>::internal_new_T_Isolate_ptr_439a9(Isolate::context(isolate), isolate);
    Tagged_Object::new_TaggedImpl_1_usize(
        Factory::NewBlockContext(Isolate::factory(isolate), current, scope_info)
            .internal_op_deref_const_6bcd5()
            .base
            .base,
    )
}

pub unsafe fn Runtime_DeleteLookupSlot(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_DeleteLookupSlot(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_DeleteLookupSlot(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let name = args.at::<String_>(0);
    let mut index: i32 = 0;
    let mut attributes: PropertyAttributes = 0;
    let mut flag: InitializationFlag = 0;
    let mut mode: VariableMode = 0;
    let context = Handle::<Context>::internal_new_T_Isolate_ptr_8d6f3(Isolate::context(isolate), isolate);
    let holder = DirectHandle::<Object>::internal_new_T_674_f08ef(Context::Lookup(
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
    if IsContext(holder.internal_op_deref_const_1a7e3()) || IsSourceTextModule(holder.internal_op_deref_const_1a7e3()) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).false_value().base.base.base,
        );
    }
    // The slot was found in a JSReceiver, either a context extension object,
    // the global object, or the subject of a with.  Try to delete it
    // (respecting DONT_DELETE).
    let object =
        internal_Cast_T_SourceLocation_520_cef79::<Object, JSReceiver>(holder, SourceLocation::CurrentIfDebug());
    let result = JSReceiver::DeleteProperty_Isolate_ptr(
        isolate,
        object,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<String_>(name),
        language_mode::kSloppy,
    );
    if result.v8_IsEmpty_const_ccf13() {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        ReadOnlyRoots::new_Isolate_ptr(isolate)
            .boolean_value(Maybe::<bool>::v8_FromJust_const_fc48b(&raw const result))
            .base
            .base
            .base,
    )
}

pub unsafe fn LoadLookupSlot(
    isolate: *mut Isolate,
    name: Handle<String_>,
    should_throw: ShouldThrow,
    receiver_return: *mut Handle<Object>,
) -> MaybeDirectHandle<Object> {
    let mut index: i32 = 0;
    let mut attributes: PropertyAttributes = 0;
    let mut flag: InitializationFlag = 0;
    let mut mode: VariableMode = 0;
    let context = Handle::<Context>::internal_new_T_Isolate_ptr_8d6f3(Isolate::context(isolate), isolate);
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
        return MaybeDirectHandle::<Object>::new();
    }
    if !holder.base.is_null() && IsSourceTextModule(holder.internal_op_deref_const_2e33d()) {
        let receiver =
            Handle::<Object>::new_T_172::<Undefined>(FactoryBase::<Factory>::internal_undefined_value_cd139(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            ));
        let mut value = SourceTextModule::LoadVariable(
            isolate,
            DirectHandle::<SourceTextModule>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
                Object,
                SourceTextModule,
            >(
                holder, SourceLocation::CurrentIfDebug()
            )),
            index,
        );
        // Check for uninitialized bindings. This looks at the value rather than
        // at {flag}, so that it also covers imports, whose cell belongs to the
        // exporting module. The hole must never escape as a value.
        if IsTdzHole(value.internal_op_deref_const_2e33d()) {
            let isolate_2 = isolate;
            Isolate::Throw(
                isolate_2,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::internal_NewReferenceError_MessageTemplate_T_1091_dac85::<String_>(
                        Isolate::factory(isolate_2),
                        message_template::kNotDefined,
                        name,
                    )
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
        }
        if !receiver_return.is_null() {
            *receiver_return = receiver;
        }
        return MaybeDirectHandle::<Object>::new_T_263::<Object>(value);
    }
    if index != Context::kNotFound {
        let holder_context =
            DirectHandle::<Context>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
                Object,
                Context,
            >(holder, SourceLocation::CurrentIfDebug()));
        // If the "property" we were looking for is a local variable, the
        // receiver is the global object; see ECMA-262, 3rd., 10.1.6 and 10.2.3.
        let receiver =
            Handle::<Object>::new_T_172::<Undefined>(FactoryBase::<Factory>::internal_undefined_value_cd139(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            ));
        // Check for uninitialized bindings.
        if flag == kNeedsInitialization
            && Context::IsElementTdzHole(holder_context.op_arrow().internal_op_arrow_const_e867b().op_arrow(), index)
        {
            let isolate_3 = isolate;
            Isolate::Throw(
                isolate_3,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::internal_NewReferenceError_MessageTemplate_T_1091_dac85::<String_>(
                        Isolate::factory(isolate_3),
                        message_template::kNotDefined,
                        name,
                    )
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
        }
        if !receiver_return.is_null() {
            *receiver_return = receiver;
        }
        let mut value = Context::Get(holder_context, index, isolate);
        return MaybeDirectHandle::<Object>::new_T_259::<Object>(value);
    }
    // Otherwise, if the slot was found the holder is a context extension
    // object, subject of a with, or a global object.  We read the named
    // property from it.
    if !holder.base.is_null() {
        // No need to unhole the value here.  This is taken care of by the
        // GetProperty function.
        let mut value = DirectHandle::<Object>::new();
        if !Object::GetProperty_Isolate_ptr(
            isolate,
            DirectHandle::<JSAny>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<Object, JSAny>(
                holder,
                SourceLocation::CurrentIfDebug(),
            )),
            DirectHandle::<Name>::internal_new_T_674_84c5b::<String_>(name),
        )
        .internal_To_T_const_85_50569(&raw mut value)
        {
            return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
        }
        if !receiver_return.is_null() {
            *receiver_return = if IsJSGlobalObject(holder.internal_op_deref_const_2e33d())
                || IsJSContextExtensionObject(holder.internal_op_deref_const_2e33d())
            {
                internal_Cast_T_SourceLocation_520_d4b93::<Undefined, Object>(
                    FactoryBase::<Factory>::internal_undefined_value_cd139(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                    SourceLocation::CurrentIfDebug(),
                )
            } else {
                holder
            };
        }
        return MaybeDirectHandle::<Object>::new_T_259::<Object>(value);
    }
    if should_throw == kThrowOnError {
        // The property doesn't exist - throw exception.
        let isolate_4 = isolate;
        Isolate::Throw(
            isolate_4,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewReferenceError_MessageTemplate_T_1091_dac85::<String_>(
                    Isolate::factory(isolate_4),
                    message_template::kNotDefined,
                    name,
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
    }
    // The property doesn't exist - return undefined.
    if !receiver_return.is_null() {
        *receiver_return =
            Handle::<Object>::new_T_172::<Undefined>(FactoryBase::<Factory>::internal_undefined_value_cd139(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            ));
    }
    MaybeDirectHandle::<Object>::new_T_263::<Undefined>(FactoryBase::<Factory>::internal_undefined_value_cd139(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
    ))
}

pub unsafe fn Runtime_LoadLookupSlot(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_LoadLookupSlot(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_LoadLookupSlot(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let name = args.at::<String_>(0);
    let mut result = DirectHandle::<Object>::new();
    let isolate_2 = isolate;
    if !LoadLookupSlot(isolate, name, kThrowOnError, std::ptr::null_mut::<Handle<Object>>())
        .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    result.internal_op_deref_const_1a7e3()
}

pub unsafe fn Runtime_LoadLookupSlotInsideTypeof(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_LoadLookupSlotInsideTypeof(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_LoadLookupSlotInsideTypeof(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let name = args.at::<String_>(0);
    let mut result = DirectHandle::<Object>::new();
    let isolate_2 = isolate;
    if !LoadLookupSlot(isolate, name, kDontThrow, std::ptr::null_mut::<Handle<Object>>())
        .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    result.internal_op_deref_const_1a7e3()
}

pub unsafe fn Runtime_LoadLookupSlotForCall(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> ObjectPair {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_LoadLookupSlotForCall(args, isolate)
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_LoadLookupSlotForCall(args: Arguments<0>, isolate: *mut Isolate) -> ObjectPair {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let name = args.at::<String_>(0);
    let mut value = DirectHandle::<Object>::new();
    let mut receiver = Handle::<Object>::new();
    if !LoadLookupSlot(isolate, name, kThrowOnError, &raw mut receiver).internal_To_T_const_289_0bbc7(&raw mut value) {
        return MakePair(
            Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base),
            Tagged_Object::new(),
        );
    }
    MakePair(value.internal_op_deref_const_1a7e3(), receiver.internal_op_deref_const_2e33d())
}

pub unsafe fn Runtime_LoadLookupSlotForCall_Baseline(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_LoadLookupSlotForCall_Baseline(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_LoadLookupSlotForCall_Baseline(
    args: Arguments<0>,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let name = args.at::<String_>(0);
    // Output pair is returned into two consecutive stack slots.
    let value_ret = args.slot_from_address_at(1, 0);
    let receiver_ret = args.slot_from_address_at(1, -1);
    let mut receiver = Handle::<Object>::new();
    let mut value = DirectHandle::<Object>::new();
    if !LoadLookupSlot(isolate, name, kThrowOnError, &raw mut receiver)
        .internal_ToHandle_T_const_282_87837(&raw mut value)
    {
        value_ret.store(Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        ));
        receiver_ret.store(Tagged_Object::new());
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    value_ret.store(value.internal_op_deref_const_1a7e3());
    receiver_ret.store(receiver.internal_op_deref_const_2e33d());
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn StoreLookupSlot(
    isolate: *mut Isolate,
    context: Handle<Context>,
    name: Handle<String_>,
    mut value: DirectHandle<Object>,
    language_mode: LanguageMode,
    context_lookup_flags: ContextLookupFlags,
) -> MaybeDirectHandle<Object> {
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
            return MaybeDirectHandle::<Object>::new();
        }
    } else if IsSourceTextModule(holder.internal_op_deref_const_2e33d()) {
        let module =
            DirectHandle::<SourceTextModule>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
                Object,
                SourceTextModule,
            >(
                holder, SourceLocation::CurrentIfDebug()
            ));
        // Check for uninitialized bindings, see LoadLookupSlot.
        if IsTdzHole(SourceTextModule::LoadVariable(isolate, module, index).internal_op_deref_const_2e33d()) {
            let isolate_2 = isolate;
            Isolate::Throw(
                isolate_2,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::internal_NewReferenceError_MessageTemplate_T_1091_dac85::<String_>(
                        Isolate::factory(isolate_2),
                        message_template::kNotDefined,
                        name,
                    )
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
        }
        if (attributes & READ_ONLY) == 0 {
            SourceTextModule::StoreVariable(module, index, value);
        } else {
            let isolate_3 = isolate;
            Isolate::Throw(
                isolate_3,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError(Isolate::factory(isolate_3), message_template::kConstAssign)
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
        }
        return MaybeDirectHandle::<Object>::new_T_259::<Object>(value);
    }
    // The property was found in a context slot.
    if index != Context::kNotFound {
        let holder_context =
            internal_Cast_T_SourceLocation_520_d4b93::<Object, Context>(holder, SourceLocation::CurrentIfDebug());
        if flag == kNeedsInitialization
            && Context::IsElementTdzHole(holder_context.internal_op_arrow_const_e867b().op_arrow(), index)
        {
            let isolate_4 = isolate;
            Isolate::Throw(
                isolate_4,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::internal_NewReferenceError_MessageTemplate_T_1091_dac85::<String_>(
                        Isolate::factory(isolate_4),
                        message_template::kNotDefined,
                        name,
                    )
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
        }
        if (attributes & READ_ONLY) == 0 {
            Context::Set(DirectHandle::<Context>::internal_new_T_674_f08ef(holder_context), index, value, isolate);
            let scope_info = Context::scope_info(holder_context.internal_op_arrow_const_e867b().op_arrow());
            let var_index = index.wrapping_sub(ScopeInfo::ContextHeaderLength(scope_info.op_arrow()));
            if ScopeInfo::ContextLocalMaybeAssignedFlag(scope_info.op_arrow(), var_index) == kNotAssigned {
                // Debug-evaluate can overwrite a context slot that was statically
                // marked kNotAssigned when the enclosing scope was parsed.
                Isolate::MarkContextSlotNotAssignedIsUnreliable(isolate);
            }
        } else if !is_sloppy_function_name || is_strict(language_mode) {
            let isolate_5 = isolate;
            Isolate::Throw(
                isolate_5,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError(Isolate::factory(isolate_5), message_template::kConstAssign)
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
        }
        return MaybeDirectHandle::<Object>::new_T_259::<Object>(value);
    }
    // Slow case: The property is not in a context slot.  It is either in a
    // context extension object, a property of the subject of a with, or a
    // property of the global object.
    let object: DirectHandle<JSReceiver> = if attributes != ABSENT {
        // The property exists on the holder.
        DirectHandle::<JSReceiver>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
            Object,
            JSReceiver,
        >(holder, SourceLocation::CurrentIfDebug()))
    } else if is_strict(language_mode) {
        // If absent in strict mode: throw.
        let isolate_6 = isolate;
        Isolate::Throw(
            isolate_6,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewReferenceError_MessageTemplate_T_1091_dac85::<String_>(
                    Isolate::factory(isolate_6),
                    message_template::kNotDefined,
                    name,
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
    } else {
        // If absent in sloppy mode: add the property to the global object.
        DirectHandle::<JSReceiver>::new_T_669::<JSGlobalObject>(internal_direct_handle_T_Isolate_ptr_140_6c2a3::<
            JSGlobalObject,
        >(
            Context::global_object(context.internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        ))
    };
    if !Object::SetProperty_Isolate_ptr(
        isolate,
        DirectHandle::<JSAny>::new_T_669::<JSReceiver>(object),
        DirectHandle::<Name>::internal_new_T_674_84c5b::<String_>(name),
        value,
        store_origin::kMaybeKeyed,
        v8_Nothing_135_f3b17(),
    )
    .internal_To_T_const_85_50569(&raw mut value)
    {
        return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
    }
    MaybeDirectHandle::<Object>::new_T_259::<Object>(value)
}

pub unsafe fn Runtime_StoreLookupSlot_Sloppy(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_StoreLookupSlot_Sloppy(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_StoreLookupSlot_Sloppy(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let name = args.at::<String_>(0);
    let value = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(1));
    let context = Handle::<Context>::internal_new_T_Isolate_ptr_8d6f3(Isolate::context(isolate), isolate);
    let mut result = DirectHandle::<Object>::new();
    let isolate_2 = isolate;
    if !StoreLookupSlot(isolate, context, name, value, language_mode::kSloppy, FOLLOW_CHAINS)
        .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    result.internal_op_deref_const_1a7e3()
}

pub unsafe fn Runtime_StoreLookupSlot_Strict(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_StoreLookupSlot_Strict(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_StoreLookupSlot_Strict(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let name = args.at::<String_>(0);
    let value = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(1));
    let context = Handle::<Context>::internal_new_T_Isolate_ptr_8d6f3(Isolate::context(isolate), isolate);
    let mut result = DirectHandle::<Object>::new();
    let isolate_2 = isolate;
    if !StoreLookupSlot(isolate, context, name, value, language_mode::kStrict, FOLLOW_CHAINS)
        .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    result.internal_op_deref_const_1a7e3()
}

/// Store into a dynamic declaration context for sloppy-mode block-scoped
/// function hoisting which leaks out of an eval.
pub unsafe fn Runtime_StoreLookupSlot_SloppyHoisting(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    // Store into a dynamic declaration context for sloppy-mode block-scoped
    // function hoisting which leaks out of an eval.
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_StoreLookupSlot_SloppyHoisting(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_StoreLookupSlot_SloppyHoisting(
    args: Arguments<0>,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let name = args.at::<String_>(0);
    let value = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(1));
    let lookup_flags = DONT_FOLLOW_CHAINS;
    let declaration_context = Handle::<Context>::internal_new_T_Isolate_ptr_8d6f3(
        Context::declaration_context(Isolate::context(isolate).op_arrow()),
        isolate,
    );
    let mut result = DirectHandle::<Object>::new();
    let isolate_2 = isolate;
    if !StoreLookupSlot(isolate, declaration_context, name, value, language_mode::kSloppy, lookup_flags)
        .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    result.internal_op_deref_const_1a7e3()
}

pub unsafe fn Runtime_StoreGlobalNoHoleCheckForReplLetOrConst(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_StoreGlobalNoHoleCheckForReplLetOrConst(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_StoreGlobalNoHoleCheckForReplLetOrConst(
    args: Arguments<0>,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let name = DirectHandle::<String_>::internal_new_T_674_f08ef(args.at::<String_>(0));
    let value = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(1));
    let native_context =
        DirectHandle::<Context>::internal_new_T_674_84c5b::<NativeContext>(Isolate::native_context(isolate));
    let script_contexts = DirectHandle::<ScriptContextTable>::internal_new_T_Isolate_ptr_439a9(
        Context::script_context_table(native_context.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        isolate,
    );
    let mut lookup_result = rt::room!(VariableLookupResult);
    let found = ScriptContextTable::Lookup(
        script_contexts.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        name,
        &raw mut lookup_result,
    );
    rt::check!(found, V8_Fatal, c"found");
    let script_context = DirectHandle::<Context>::internal_new_T_Isolate_ptr_439a9(
        ScriptContextTable::get(
            script_contexts.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            lookup_result.context_index,
        ),
        isolate,
    );
    if lookup_result.mode == variable_mode::kConst {
        Context::SetNoCell(
            script_context.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            lookup_result.slot_index,
            value.internal_op_deref_const_1a7e3(),
            UPDATE_WRITE_BARRIER,
        );
    } else {
        Context::Set(script_context, lookup_result.slot_index, value, isolate);
    }
    value.internal_op_deref_const_1a7e3()
}
