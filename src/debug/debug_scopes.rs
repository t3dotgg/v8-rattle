// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/debug/debug-scopes.cc, src/debug/debug-scopes.h

use crate::include::v8_maybe::{Maybe, v8_Just_T_148_b0ff5};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__functional::function::__Cr_function_fn_a6b8c;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::{__Cr_optional_15d95, __optional_storage_base_DebugScriptScope};
use crate::lib::__utility::pair::{__Cr_get_T_610_04e97, __Cr_get_T_610_8d36b};
use crate::opaque::{AllowAllocationTag, HeapObjectSizeTag};
use crate::src::ast::modules::SourceTextModuleDescriptor;
use crate::src::base::logging::{CmpLTImpl_i32_i32, V8_Fatal};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::builtins::accessors::Accessors;
use crate::src::common::globals::{
    AllocationHint, BLOCK_SCOPE, CATCH_SCOPE, CLASS_SCOPE, CONTEXT, EVAL_SCOPE, FUNCTION_SCOPE, InitializationFlag,
    LOCAL, LOOKUP, MODULE, MODULE_SCOPE, MaybeAssignedFlag, PARAMETER, REPL_GLOBAL, REPL_MODE_SCOPE, SCRIPT_SCOPE,
    SHADOW_REALM_SCOPE, ShouldThrow, UNALLOCATED, VariableAllocationInfo, VariableMode, WITH_SCOPE, allocation_type,
    kAcquireLoad, kDontThrow, kNoSourcePosition, kNotAssigned, variable_allocation_info, variable_mode,
};
use crate::src::copies::base::logging::{CmpGEImpl_i32_i32, CmpLTImpl_u32_u32};
use crate::src::debug::debug::BreakLocation;
use crate::src::debug::debug_frames::FrameInspector;
use crate::src::debug::debug_scope_info::{
    DebugScriptScope, DebugVariableInfo, EnsureDebugScriptScopeInfo, FindClosureScope, FindEvalOuterScope,
    FindInnermostScope, IsDebuggerVisibleParent,
};
use crate::src::execution::frames::{
    CommonFrame, CommonFrameWithJSLinkage, CommonFrameWithJSLinkage_vtable, JavaScriptFrame,
};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{
    DirectHandle, Handle, handle_Object, indirect_handle_Isolate_ptr, internal_direct_handle_T_Isolate_ptr_140_6c2a3,
    internal_handle_T_Isolate_ptr_72_3c72b, internal_handle_T_Isolate_ptr_72_a2e4f,
};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::api_callbacks::AccessorInfo;
use crate::src::objects::casting::{
    CheckedCast_6cb8, internal_Cast_T_SourceLocation_520_d1ea1, internal_Cast_T_SourceLocation_520_d4b93,
    internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15, internal_Cast_Tagged_Object_SourceLocation_520_19179,
};
use crate::src::objects::cell::Cell;
use crate::src::objects::contexts::{Context, ScriptContextTable};
use crate::src::objects::debug_objects::{DebugInfo, DebugScriptScopeInfo};
use crate::src::objects::elements_kind::TERMINAL_FAST_ELEMENTS_KIND;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase_FixedArray_Object, kDefaultMode};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::heap_object::{IsContext, IsJSObject_Tagged_HeapObject, IsNativeContext_Tagged_HeapObject};
use crate::src::objects::hole::{OptimizedOut, TdzHole};
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_generator::JSGeneratorObject;
use crate::src::objects::js_objects::{JSGlobalProxy, JSObject, JSReceiver};
use crate::src::objects::keys::{KeyAccumulator, get_keys_conversion, key_collection_mode};
use crate::src::objects::lookup::LookupIterator;
use crate::src::objects::name::Name;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::Undefined;
use crate::src::objects::oddball_predicates::{
    IsOptimizedOut, IsTdzHole, IsTheHole, IsUndefined, IsUndefined_Tagged_HeapObject,
};
use crate::src::objects::property_details::{ENUMERABLE_STRINGS, NONE};
use crate::src::objects::scope_info::{
    ScopeInfo, ScopeInfo_LocalNamesRange, ScopeInfo_LocalNamesRange_Iterator_, VariableLookupResult, op_ne,
};
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::source_text_module::SourceTextModule;
use crate::src::objects::string::{InternalizedString, String_};
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object, internal_Tagged_c3d49};
use crate::src::objects::union::JSAny;

impl ScopeIterator {
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, frame_inspector: *mut FrameInspector) {
        (*this).isolate_ = isolate;
        (*this).frame_inspector_ = frame_inspector;
        (*this).generator_ = Handle::<JSGeneratorObject>::new();
        (*this).function_ = FrameInspector::GetFunction((*this).frame_inspector_);
        (*this).context_ = Handle::<Context>::new();
        (*this).script_ = FrameInspector::GetScript((*this).frame_inspector_);
        (*this).debug_scope_info_ = Handle::<DebugScriptScopeInfo>::new();
        (*this).start_scope_index_ = -1;
        (*this).closure_scope_index_ = -1;
        (*this).current_scope_index_ = -1;
        (*this).seen_script_scope_ = false;
        (*this).ignore_nested_scopes_ = false;
        if !IsContext(FrameInspector::GetContext(frame_inspector).internal_op_deref_const_2e33d()) {
            // Optimized frame, context or function cannot be materialized. Give up.
            return;
        }
        (*this).context_ = internal_Cast_T_SourceLocation_520_d4b93::<Object, Context>(
            FrameInspector::GetContext(frame_inspector),
            SourceLocation::CurrentIfDebug(),
        );
        // We should not instantiate a ScopeIterator for wasm frames.
        Self::TryParseAndRetrieveScopes(this);
    }

    pub unsafe fn dtor(this: *mut Self) {}

    /// Similar to JSFunction::GetName return the function's name or it's inferred
    /// name.
    pub unsafe fn GetFunctionDebugName(this: *const Self) -> DirectHandle<Object> {
        if !(*this).function_.base.is_null() {
            return DirectHandle::<Object>::new_T_669::<String_>(JSFunction::GetDebugName(
                (*this).isolate_,
                DirectHandle::<JSFunction>::internal_new_T_674_f08ef((*this).function_),
                StrongAlias::<AllowAllocationTag, bool>::base_new_T_68e01(true),
            ));
        }
        if Self::HasScope(this) {
            // If the enclosing function has no context, `context_->closure_context()`
            // belongs to some further outer function and can't be used for the name.
            let mut scope = __Cr_optional_15d95::<DebugScriptScope>::__Cr_new_T_389_124fd(Self::current_scope(this));
            while __optional_storage_base_DebugScriptScope::__Cr_has_value_const_8f61d(
                &raw const scope.base.base.base.base.base,
            ) && !DebugScriptScope::is_function_scope(
                __Cr_optional_15d95::<DebugScriptScope>::__Cr_op_arrow_35013(&raw mut scope),
            ) {
                scope = DebugScriptScope::parent(__Cr_optional_15d95::<DebugScriptScope>::__Cr_op_arrow_35013(
                    &raw mut scope,
                ));
            }
            if !__optional_storage_base_DebugScriptScope::__Cr_has_value_const_8f61d(
                &raw const scope.base.base.base.base.base,
            ) || !DebugScriptScope::needs_context(__Cr_optional_15d95::<DebugScriptScope>::__Cr_op_arrow_35013(
                &raw mut scope,
            )) {
                return DirectHandle::<Object>::internal_new_T_674_84c5b::<Undefined>(
                    FactoryBase::<Factory>::internal_undefined_value_cd139(
                        Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>
                    ),
                );
            }
        }
        if !IsNativeContext_Tagged_HeapObject((*this).context_.internal_op_deref_const_a21ff().base) {
            let closure_info = Context::scope_info(
                Context::closure_context((*this).context_.internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
            );
            let debug_name = DirectHandle::<String_>::internal_new_T_Isolate_ptr_439a9(
                ScopeInfo::FunctionDebugName(closure_info.op_arrow()),
                (*this).isolate_,
            );
            if String_::length(debug_name.op_arrow().internal_op_arrow_const_e867b().op_arrow()) > 0 {
                return DirectHandle::<Object>::new_T_669::<String_>(debug_name);
            }
        }
        DirectHandle::<Object>::internal_new_T_674_84c5b::<Undefined>(
            FactoryBase::<Factory>::internal_undefined_value_cd139(
                Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>
            ),
        )
    }

    pub unsafe fn ctor_DirectHandle_JSFunction(
        this: *mut Self,
        isolate: *mut Isolate,
        function: DirectHandle<JSFunction>,
    ) {
        (*this).isolate_ = isolate;
        (*this).frame_inspector_ = std::ptr::null_mut::<FrameInspector>();
        (*this).generator_ = Handle::<JSGeneratorObject>::new();
        (*this).function_ = Handle::<JSFunction>::new();
        (*this).context_ = Handle::<Context>::internal_new_T_Isolate_ptr_8d6f3(
            JSFunction::context(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        );
        (*this).script_ = Handle::<Script>::new();
        (*this).debug_scope_info_ = Handle::<DebugScriptScopeInfo>::new();
        (*this).start_scope_index_ = -1;
        (*this).closure_scope_index_ = -1;
        (*this).current_scope_index_ = -1;
        (*this).seen_script_scope_ = false;
        (*this).ignore_nested_scopes_ = false;
        if !SharedFunctionInfo::IsSubjectToDebugging(
            JSFunction::shared(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
        ) {
            (*this).context_ = Handle::<Context>::new();
            return;
        }
        (*this).script_ = internal_handle_T_Isolate_ptr_72_3c72b::<Script>(
            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Script>(
                SharedFunctionInfo::script(
                    JSFunction::shared(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        Self::UnwrapEvaluationContext(this);
    }

    pub unsafe fn ctor_Handle_JSGeneratorObject(
        this: *mut Self,
        isolate: *mut Isolate,
        generator: Handle<JSGeneratorObject>,
    ) {
        (*this).isolate_ = isolate;
        (*this).frame_inspector_ = std::ptr::null_mut::<FrameInspector>();
        (*this).generator_ = generator;
        (*this).function_ = Handle::<JSFunction>::internal_new_T_Isolate_ptr_8d6f3(
            JSGeneratorObject::function(generator.internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        );
        (*this).context_ = Handle::<Context>::internal_new_T_Isolate_ptr_8d6f3(
            JSGeneratorObject::context(generator.internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        );
        (*this).script_ = Handle::<Script>::internal_new_T_Isolate_ptr_8d6f3(
            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Script>(
                SharedFunctionInfo::script(
                    JSFunction::shared((*this).function_.internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        (*this).debug_scope_info_ = Handle::<DebugScriptScopeInfo>::new();
        (*this).start_scope_index_ = -1;
        (*this).closure_scope_index_ = -1;
        (*this).current_scope_index_ = -1;
        (*this).seen_script_scope_ = false;
        (*this).ignore_nested_scopes_ = false;
        rt::check!(
            SharedFunctionInfo::IsSubjectToDebugging(
                JSFunction::shared((*this).function_.internal_op_arrow_const_e867b().op_arrow()).op_arrow()
            ),
            V8_Fatal,
            c"function_->shared()->IsSubjectToDebugging()"
        );
        Self::TryParseAndRetrieveScopes(this);
    }

    /// Restart to the first scope and context.
    pub unsafe fn Restart(this: *mut Self) {
        (*this).function_ = FrameInspector::GetFunction((*this).frame_inspector_);
        (*this).context_ = internal_Cast_T_SourceLocation_520_d4b93::<Object, Context>(
            FrameInspector::GetContext((*this).frame_inspector_),
            SourceLocation::CurrentIfDebug(),
        );
        // Iteration may have moved on to the caller's script of a direct eval.
        (*this).script_ = FrameInspector::GetScript((*this).frame_inspector_);
        (*this).debug_scope_info_ = EnsureDebugScriptScopeInfo(
            (*this).isolate_,
            DirectHandle::<Script>::internal_new_T_674_f08ef((*this).script_),
        );
        (*this).current_scope_index_ = (*this).start_scope_index_;
        if (*this).ignore_nested_scopes_ {
            Self::UnwindToClosureContext(this);
        }
        Self::UnwrapEvaluationContext(this);
        (*this).seen_script_scope_ = false;
    }

    pub unsafe fn TryParseAndRetrieveScopes(this: *mut Self) {
        // Catch the case when the debugger stops in an internal function.
        let shared_info = DirectHandle::<SharedFunctionInfo>::internal_new_T_Isolate_ptr_439a9(
            JSFunction::shared((*this).function_.internal_op_arrow_const_e867b().op_arrow()),
            (*this).isolate_,
        );
        if IsUndefined_Tagged_HeapObject(SharedFunctionInfo::script(
            shared_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        )) {
            (*this).start_scope_index_ = -1;
            (*this).closure_scope_index_ = -1;
            (*this).current_scope_index_ = (*this).closure_scope_index_;
            (*this).context_ = internal_handle_T_Isolate_ptr_72_3c72b::<Context>(
                JSFunction::context((*this).function_.internal_op_arrow_const_e867b().op_arrow()),
                (*this).isolate_,
            );
            (*this).function_ = Handle::<JSFunction>::new();
            return;
        }
        let mut ignore_nested_scopes = false;
        if SharedFunctionInfo::HasBreakInfo(
            shared_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            (*this).isolate_,
        ) && !(*this).frame_inspector_.is_null()
        {
            // The source position at return is always the end of the function,
            // which is not consistent with the current scope chain. Therefore all
            // nested with, catch and block contexts are skipped, and we can only
            // inspect the function scope.
            // This can only happen if we set a break point inside right before the
            // return, which requires a debug info to be available.
            let debug_info = Handle::<DebugInfo>::internal_new_T_Isolate_ptr_8d6f3(
                SharedFunctionInfo::GetDebugInfo(
                    shared_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    (*this).isolate_,
                ),
                (*this).isolate_,
            );
            // Find the break point where execution has stopped.
            let location = BreakLocation::FromFrame(debug_info, Self::GetFrame(this));
            ignore_nested_scopes = BreakLocation::IsReturn(&raw const location);
        }
        let script = DirectHandle::<Script>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Script>(
                SharedFunctionInfo::script(shared_info.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            (*this).isolate_,
        );
        (*this).debug_scope_info_ = EnsureDebugScriptScopeInfo((*this).isolate_, script);
        if (*this).debug_scope_info_.base.is_null() {
            // A failed reparse indicates that the preparser has diverged from the
            // parser, that the preparse data given to the initial parse was faulty, or
            // a stack overflow.
            // Silently fail by presenting an empty context chain.
            (*this).context_ = Handle::<Context>::new();
            return;
        }
        let mut debug_closure_scope = FindClosureScope(
            DirectHandle::<DebugScriptScopeInfo>::internal_new_T_674_f08ef((*this).debug_scope_info_),
            shared_info.internal_op_deref_const_6bcd5(),
        );
        if !__optional_storage_base_DebugScriptScope::__Cr_has_value_const_8f61d(
            &raw const debug_closure_scope.base.base.base.base.base,
        ) {
            (*this).context_ = Handle::<Context>::new();
            return;
        }
        (*this).closure_scope_index_ =
            (*__Cr_optional_15d95::<DebugScriptScope>::__Cr_op_arrow_35013(&raw mut debug_closure_scope)).scope_index();
        (*this).start_scope_index_ = FindInnermostScope(
            *__Cr_optional_15d95::<DebugScriptScope>::__Cr_op_deref_c7901(&raw mut debug_closure_scope),
            Self::GetSourcePosition(this),
        )
        .scope_index();
        (*this).current_scope_index_ = (*this).start_scope_index_;
        if ignore_nested_scopes {
            (*this).ignore_nested_scopes_ = true;
            (*this).current_scope_index_ = (*this).closure_scope_index_;
            (*this).start_scope_index_ = (*this).current_scope_index_;
            Self::UnwindToClosureContext(this);
        }
        Self::UnwrapEvaluationContext(this);
    }

    pub unsafe fn UnwindToClosureContext(this: *mut Self) {
        // ignore_nested_scopes_ is only used for the return-position breakpoint,
        // so we can safely assume that the closure context for the current
        // function exists if it needs one. The `Return` bytecode does not pop
        // block, catch or with contexts, so the frame's context may still be one
        // of those. If the closure scope doesn't need a context, the scopes outside
        // of it start with the function's context.
        if DebugScriptScope::needs_context(&Self::closure_scope(this)) {
            (*this).context_ = internal_handle_T_Isolate_ptr_72_3c72b::<Context>(
                Context::closure_context((*this).context_.internal_op_arrow_const_e867b().op_arrow()),
                (*this).isolate_,
            );
        } else {
            (*this).context_ = internal_handle_T_Isolate_ptr_72_3c72b::<Context>(
                JSFunction::context((*this).function_.internal_op_arrow_const_e867b().op_arrow()),
                (*this).isolate_,
            );
        }
    }

    pub unsafe fn UnwrapEvaluationContext_Tagged_Context(
        context: internal_Tagged_c3d49<Context, Tagged_HeapObject>,
    ) -> internal_Tagged_c3d49<Context, Tagged_HeapObject> {
        if !Context::IsDebugEvaluateContext(context.op_arrow()) {
            return context;
        }
        let mut current = context;
        loop {
            let wrapped = Context::GetNoCell(current.op_arrow(), Context::WRAPPED_CONTEXT_INDEX as i32);
            if IsContext(wrapped) {
                current = internal_Cast_Tagged_Object_SourceLocation_520_19179::<Context>(
                    wrapped,
                    SourceLocation::CurrentIfDebug(),
                );
            } else {
                current = Context::previous(current.op_arrow());
            }
            if !Context::IsDebugEvaluateContext(current.op_arrow()) {
                break;
            }
        }
        current
    }

    pub unsafe fn UnwrapEvaluationContext(this: *mut Self) {
        (*this).context_ = internal_handle_T_Isolate_ptr_72_3c72b::<Context>(
            Self::UnwrapEvaluationContext_Tagged_Context((*this).context_.internal_op_deref_const_a21ff()),
            (*this).isolate_,
        );
    }

    pub unsafe fn MaterializeScopeDetails(this: *mut Self) -> DirectHandle<JSObject> {
        // Calculate the size of the result.
        let details = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>,
                Self::kScopeDetailsSize as u32,
                allocation_type::kYoung,
                AllocationHint::new(),
            ),
        );
        // Fill in scope details.
        TaggedArrayBase_FixedArray_Object::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
            details.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
            Self::kScopeDetailsTypeIndex as u32,
            Smi::FromInt(Self::Type(this) as i32),
        );
        let scope_object =
            DirectHandle::<JSObject>::internal_new_T_674_f08ef(Self::ScopeObject(this, scope_iterator_mode::ALL));
        TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
            details.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
            Self::kScopeDetailsObjectIndex as u32,
            Tagged_Object::new_TaggedImpl_1_usize(scope_object.internal_op_deref_const_6bcd5().base.base),
            kDefaultMode,
        );
        if Self::Type(this) == Self::ScopeTypeGlobal || Self::Type(this) == Self::ScopeTypeScript {
            return DirectHandle::<JSObject>::internal_new_T_674_84c5b::<JSArray>(Factory::NewJSArrayWithElements(
                Isolate::factory((*this).isolate_),
                DirectHandle::<FixedArrayBase>::new_T_669::<FixedArray>(details),
                TERMINAL_FAST_ELEMENTS_KIND,
                allocation_type::kYoung,
            ));
        } else if Self::HasContext(this) {
            let closure_name = Self::GetFunctionDebugName(this);
            TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                details.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                Self::kScopeDetailsNameIndex as u32,
                closure_name.internal_op_deref_const_1a7e3(),
                kDefaultMode,
            );
            TaggedArrayBase_FixedArray_Object::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
                details.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                Self::kScopeDetailsStartPositionIndex as u32,
                Smi::FromInt(Self::start_position(this)),
            );
            TaggedArrayBase_FixedArray_Object::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
                details.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                Self::kScopeDetailsEndPositionIndex as u32,
                Smi::FromInt(Self::end_position(this)),
            );
            if Self::InInnerScope(this) {
                TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                    details.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *mut TaggedArrayBase_FixedArray_Object,
                    Self::kScopeDetailsFunctionIndex as u32,
                    Tagged_Object::new_TaggedImpl_1_usize((*this).function_.internal_op_deref_const_a21ff().base.base),
                    kDefaultMode,
                );
            }
        }
        DirectHandle::<JSObject>::internal_new_T_674_84c5b::<JSArray>(Factory::NewJSArrayWithElements(
            Isolate::factory((*this).isolate_),
            DirectHandle::<FixedArrayBase>::new_T_669::<FixedArray>(details),
            TERMINAL_FAST_ELEMENTS_KIND,
            allocation_type::kYoung,
        ))
    }

    pub unsafe fn HasPositionInfo(this: *mut Self) -> bool {
        Self::HasScope(this)
            || !IsNativeContext_Tagged_HeapObject((*this).context_.internal_op_deref_const_a21ff().base)
    }

    pub unsafe fn start_position(this: *mut Self) -> i32 {
        if Self::HasScope(this) {
            return DebugScriptScope::start_position(&Self::current_scope(this));
        }
        if IsNativeContext_Tagged_HeapObject((*this).context_.internal_op_deref_const_a21ff().base) {
            return 0;
        }
        ScopeInfo::StartPosition(
            Context::scope_info(
                Context::closure_context((*this).context_.internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
            )
            .op_arrow(),
        )
    }

    pub unsafe fn end_position(this: *mut Self) -> i32 {
        if Self::HasScope(this) {
            return DebugScriptScope::end_position(&Self::current_scope(this));
        }
        if IsNativeContext_Tagged_HeapObject((*this).context_.internal_op_deref_const_a21ff().base) {
            return 0;
        }
        ScopeInfo::EndPosition(
            Context::scope_info(
                Context::closure_context((*this).context_.internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
            )
            .op_arrow(),
        )
    }

    /// Returns whether the current scope declares any variables.
    pub unsafe fn DeclaresLocals(this: *const Self, mode: ScopeIterator_Mode) -> bool {
        let type_ = Self::Type(this);
        if type_ == Self::ScopeTypeWith {
            return mode == scope_iterator_mode::ALL;
        }
        if type_ == Self::ScopeTypeGlobal {
            return mode == scope_iterator_mode::ALL;
        }
        let mut declares_local = false;
        let visitor = ScopeIterator_DeclaresLocals_Lambda { declares_local: &raw mut declares_local };
        {
            rt::temp!(t_1, __Cr_function_fn_a6b8c);
            __Cr_function_fn_a6b8c::__Cr_ctor_Lambda_void_Lambda_647_ea003(t_1.p(), visitor);
            Self::VisitScope(this, t_1.live(), mode);
        }
        declares_local
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopeIterator_DeclaresLocals_Lambda {
    pub declares_local: *mut bool,
}

impl ScopeIterator_DeclaresLocals_Lambda {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        name: DirectHandle<String_>,
        value: DirectHandle<Object>,
        scope_type: ScopeIterator_ScopeType,
    ) -> bool {
        *(*this).declares_local = true;
        true
    }
}

impl ScopeIterator {
    /// Classifies the variables declared by the current scope.
    pub unsafe fn GetVariableInfo(this: *const Self, mode: ScopeIterator_Mode) -> ScopeIterator_VariableInfo {
        let type_ = Self::Type(this);
        // `with` and global scopes are backed by arbitrary objects. Consistent with
        // DeclaresLocals(), we treat them as having available variables.
        if type_ == Self::ScopeTypeWith || type_ == Self::ScopeTypeGlobal {
            return if mode == scope_iterator_mode::ALL {
                scope_iterator_variable_info::kAvailable
            } else {
                scope_iterator_variable_info::kEmpty
            };
        }
        let mut result = scope_iterator_variable_info::kEmpty;
        let visitor = ScopeIterator_GetVariableInfo_Lambda { result: &raw mut result };
        {
            rt::temp!(t_1, __Cr_function_fn_a6b8c);
            __Cr_function_fn_a6b8c::__Cr_ctor_Lambda_void_Lambda_647_f473f(t_1.p(), visitor);
            Self::VisitScope(this, t_1.live(), mode);
        }
        result
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopeIterator_GetVariableInfo_Lambda {
    pub result: *mut ScopeIterator_VariableInfo,
}

impl ScopeIterator_GetVariableInfo_Lambda {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        name: DirectHandle<String_>,
        value: DirectHandle<Object>,
        scope_type: ScopeIterator_ScopeType,
    ) -> bool {
        // Keep in sync with ScopeObject(), which installs the "value unavailable"
        // accessor for these values.
        if IsOptimizedOut(value.internal_op_deref_const_1a7e3()) || IsTdzHole(value.internal_op_deref_const_1a7e3()) {
            *(*this).result = scope_iterator_variable_info::kAllUnavailable;
            return false;
        }
        *(*this).result = scope_iterator_variable_info::kAvailable;
        true
    }
}

impl ScopeIterator {
    /// Returns whether the current scope should be ignored by debugger scope
    /// numbers.
    pub unsafe fn ShouldIgnore(this: *const Self) -> bool {
        // Empty scopes are reported (e.g. so that they can be matched against
        // source maps), except for an empty script scope or eval scope. The latter
        // is also the root scope of wrapped functions and Function() functions.
        (Self::Type(this) == Self::ScopeTypeScript
            || (Self::HasScope(this) && DebugScriptScope::scope_type(&Self::current_scope(this)) == EVAL_SCOPE))
            && !Self::DeclaresLocals(this, scope_iterator_mode::ALL)
    }

    /// Advances the iterator by the given scope number, skipping ignored scopes.
    /// Returns true if the scope was found, false otherwise.
    pub unsafe fn AdvanceToScopeNumber(this: *mut Self, mut scope_number: i32) -> bool {
        while !Self::Done(this) && Self::ShouldIgnore(this) {
            Self::Next(this);
        }
        while !Self::Done(this) && scope_number > 0 {
            scope_number = scope_number.wrapping_sub(1);
            Self::Next(this);
            while !Self::Done(this) && Self::ShouldIgnore(this) {
                Self::Next(this);
            }
        }
        scope_number == 0 && !Self::Done(this)
    }

    pub unsafe fn InPausedFunctionScopes(this: *const Self) -> bool {
        if (*this).function_.base.is_null() || !Self::HasScope(this) {
            return false;
        }
        // `function_` is only reset after Next() has moved past the closure scope,
        // so explicitly check that the closure scope is (an ancestor of) the current
        // scope.
        let mut scope = __Cr_optional_15d95::<DebugScriptScope>::__Cr_new_T_389_124fd(Self::current_scope(this));
        while __optional_storage_base_DebugScriptScope::__Cr_has_value_const_8f61d(
            &raw const scope.base.base.base.base.base,
        ) {
            if (*__Cr_optional_15d95::<DebugScriptScope>::__Cr_op_arrow_35013(&raw mut scope)).scope_index()
                == (*this).closure_scope_index_
            {
                return true;
            }
            scope =
                DebugScriptScope::parent(__Cr_optional_15d95::<DebugScriptScope>::__Cr_op_arrow_35013(&raw mut scope));
        }
        false
    }

    /// Whether `context_` belongs to the current script (`script_`).
    ///
    /// ScopeIterator walks the static DebugScriptScope tree (`current_scope()` in
    /// `script_`) in lockstep with the runtime Context chain (`context_`), and
    /// HasContext() matches a context-requiring static scope to `context_` by
    /// comparing UniqueIdInScript().
    ///
    /// UniqueIdInScript() is only unique within a single script (character start
    /// offset for ordinary scopes, or -2 for both EVAL_SCOPE and MODULE_SCOPE).
    /// When execution pauses before an inner scope's runtime context has been
    /// pushed (or after all contexts created inside an eval / new Function script
    /// have been unwound while `current_scope()` has not yet crossed
    /// FindEvalOuterScope()), `context_` already points to an enclosing runtime
    /// context created outside the paused function or by an outer/caller script.
    ///
    /// Returns true iff `context_` was allocated for a scope in `script_` (and,
    /// while still inside InPausedFunctionScopes(), inside the paused function
    /// itself rather than its outer creation context `function_->context()`,
    /// except for top-level script/module code which executes directly in its own
    /// ScriptContext/ModuleContext), making UniqueIdInScript() comparison with
    /// `current_scope()` meaningful.
    pub unsafe fn ContextBelongsToCurrentScript(this: *const Self) -> bool {
        if !Self::HasScope(this) {
            return true;
        }
        let closure_created_in_own_context = DebugScriptScope::is_script_scope(&Self::current_scope(this))
            || DebugScriptScope::is_module_scope(&Self::current_scope(this));
        // 1. While we are still inside the scopes of the paused function,
        // *context_ == UnwrapEvaluationContext(function_->context()) indicates that
        // none of the paused function's own contexts have been pushed yet (e.g.
        // pausing in a function before context allocation). Top-level script and
        // module functions are the exception because they execute directly within
        // their own ScriptContext / ModuleContext.
        if Self::InPausedFunctionScopes(this) {
            if !closure_created_in_own_context
                && (*this).context_.internal_op_deref_const_a21ff().base.base.op_eq::<1>(
                    Self::UnwrapEvaluationContext_Tagged_Context(JSFunction::context(
                        (*this).function_.internal_op_arrow_const_e867b().op_arrow(),
                    ))
                    .base
                    .base,
                )
            {
                return false;
            }
            return true;
        }
        // 2. If the current script is a direct eval script, walk the caller's
        // ScopeInfo chain. If context_ matches the eval call site's ScopeInfo or any
        // enclosing caller scope, the runtime context chain has already unwound into
        // the caller script, so context_ does not belong to script_.
        if Script::has_eval_from_scope_info((*this).script_.internal_op_arrow_const_e867b().op_arrow()) {
            let mut eval_caller = internal_Cast_Tagged_Object_SourceLocation_520_19179::<ScopeInfo>(
                Script::eval_from_scope_info((*this).script_.internal_op_arrow_const_e867b().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            );
            loop {
                if Context::scope_info((*this).context_.internal_op_arrow_const_e867b().op_arrow())
                    .base
                    .base
                    .op_eq::<1>(eval_caller.base.base)
                {
                    return false;
                }
                if !ScopeInfo::HasOuterScopeInfo(eval_caller.op_arrow()) {
                    break;
                }
                eval_caller = ScopeInfo::OuterScopeInfo(eval_caller.op_arrow());
            }
        }
        // 3. For any other inner scope not in the paused function, reaching a
        // NativeContext, ScriptContext, or ModuleContext means all runtime contexts
        // allocated by the current script have been unwound, unless current_scope()
        // is itself the top-level script or module scope.
        if !closure_created_in_own_context
            && (IsNativeContext_Tagged_HeapObject((*this).context_.internal_op_deref_const_a21ff().base)
                || Context::IsScriptContext((*this).context_.internal_op_arrow_const_e867b().op_arrow())
                || Context::IsModuleContext((*this).context_.internal_op_arrow_const_e867b().op_arrow()))
        {
            return false;
        }
        true
    }

    pub unsafe fn HasContext(this: *const Self) -> bool {
        if Self::HasScope(this) && Self::NeedsContext(this) {
            // In rare cases we pause in a scope that doesn't have its context pushed
            // yet. E.g. when pausing in for-of loop headers (see
            // https://crbug.com/399002824).
            if !Self::ContextBelongsToCurrentScript(this) {
                return false;
            }
            // Otherwise, context_ belongs to the same script as current_scope() and
            // we can detect a not-yet-pushed context by comparing the scope ID of the
            // parsed scope and the runtime scope.
            if DebugScriptScope::unique_id_in_script(&Self::current_scope(this))
                != ScopeInfo::UniqueIdInScript(
                    Context::scope_info((*this).context_.internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
                )
            {
                return false;
            }
        }
        !Self::HasScope(this) || Self::NeedsContext(this)
    }

    pub unsafe fn NeedsContext(this: *const Self) -> bool {
        let needs_context = DebugScriptScope::needs_context(&Self::current_scope(this));
        // We try very hard to ensure that a function's context is already
        // available when we pause right at the beginning of that function.
        // This can be tricky when we pause via stack check or via
        // `BreakOnNextFunctionCall`, which happens normally in the middle of frame
        // construction and we have to "step into" the function first.
        //
        // We check this by ensuring that the current context is not the closure
        // context should the function need one. In that case the function has already
        // pushed the context and we are good.
        rt::check!(!(needs_context && (*this).current_scope_index_ == (*this).closure_scope_index_ && (DebugScriptScope::is_function_scope(&Self::current_scope(this)) || DebugScriptScope::is_eval_scope(&Self::current_scope(this))) && !(*this).function_.base.is_null()) || Self::UnwrapEvaluationContext_Tagged_Context(JSFunction::context((*this).function_.internal_op_arrow_const_e867b().op_arrow())).base.base.op_ne::<1>((*this).context_.internal_op_deref_const_a21ff().base.base), V8_Fatal, c"needs_context && current_scope_index_ == closure_scope_index_ && (current_scope().is_function_scope() || current_scope().is_eval_scope()) && !function_.is_null() implies UnwrapEvaluationContext(function_->context()) != *context_");
        needs_context
    }

    pub unsafe fn AdvanceOneContext(this: *mut Self) {
        (*this).context_ = internal_handle_T_Isolate_ptr_72_3c72b::<Context>(
            Context::previous((*this).context_.internal_op_arrow_const_e867b().op_arrow()),
            (*this).isolate_,
        );
    }

    pub unsafe fn AdvanceScope(this: *mut Self) {
        if Self::NeedsAndHasContext(this) {
            // current_scope() needs a context so moving one scope up requires us to
            // also move up one context.
            Self::AdvanceOneContext(this);
        }
        let origin = Self::current_scope(this);
        let mut parent = DebugScriptScope::parent(&raw const origin);
        while __optional_storage_base_DebugScriptScope::__Cr_has_value_const_8f61d(
            &raw const parent.base.base.base.base.base,
        ) {
            (*this).current_scope_index_ =
                (*__Cr_optional_15d95::<DebugScriptScope>::__Cr_op_arrow_35013(&raw mut parent)).scope_index();
            if IsDebuggerVisibleParent(
                &raw const origin,
                __Cr_optional_15d95::<DebugScriptScope>::__Cr_op_deref_c7901(&raw mut parent),
            ) {
                return;
            }
            if Self::NeedsAndHasContext(this) {
                Self::AdvanceOneContext(this);
            }
            parent =
                DebugScriptScope::parent(__Cr_optional_15d95::<DebugScriptScope>::__Cr_op_arrow_35013(&raw mut parent));
        }
        let mut outer =
            FindEvalOuterScope((*this).isolate_, DirectHandle::<Script>::internal_new_T_674_f08ef((*this).script_));
        if __Cr_optional_15d95::<DebugScriptScope>::__Cr_to_bool_const_7821f(&raw const outer) {
            // The root scope of the paused script is either the closure scope itself
            // or one of its ancestors, so we have left the paused function by now.
            // Reset `function_` right away: `closure_scope_index_` indexes into the
            // paused script's scope tree, so comparing it with `current_scope_index_`
            // in the caller's script tree is meaningless (e.g. both are 0 when
            // pausing in the top-level code of a direct eval called from another
            // eval's top-level code).
            // Do not skip `outer` if `outer->is_hidden()` is true: like
            // `TryParseAndRetrieveScopes()`, `FindEvalOuterScope()` lands on the
            // innermost scope at the eval call site (such as the outer block scope
            // of a `for (let ...)` loop when eval is called in the initializer).
            (*this).function_ = Handle::<JSFunction>::new();
            (*this).script_ = internal_handle_T_Isolate_ptr_72_3c72b::<Script>(
                internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Script>(
                    SharedFunctionInfo::script(
                        Script::eval_from_shared((*this).script_.internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
                (*this).isolate_,
            );
            (*this).debug_scope_info_ = internal_handle_T_Isolate_ptr_72_3c72b::<DebugScriptScopeInfo>(
                (*__Cr_optional_15d95::<DebugScriptScope>::__Cr_op_arrow_35013(&raw mut outer))
                    .info()
                    .internal_op_deref_const_6bcd5(),
                (*this).isolate_,
            );
            (*this).current_scope_index_ =
                (*__Cr_optional_15d95::<DebugScriptScope>::__Cr_op_arrow_35013(&raw mut outer)).scope_index();
        } else {
            // We left the root of the outermost scope tree we can reach (e.g. the
            // root of an indirect eval, a `new Function` or a wrapped function).
            // Continue with the runtime context chain.
            (*this).current_scope_index_ = -1;
        }
    }

    pub unsafe fn AdvanceContext(this: *mut Self) { Self::AdvanceOneContext(this); }

    /// Move to the next scope.
    pub unsafe fn Next(this: *mut Self) {
        let scope_type = Self::Type(this);
        if scope_type == Self::ScopeTypeGlobal {
            // The global scope is always the last in the chain.
            (*this).context_ = Handle::<Context>::new();
            return;
        }
        let leaving_closure = (*this).current_scope_index_ == (*this).closure_scope_index_;
        if scope_type == Self::ScopeTypeScript {
            (*this).seen_script_scope_ = true;
            if Context::IsScriptContext((*this).context_.internal_op_arrow_const_e867b().op_arrow()) {
                (*this).context_ = internal_handle_T_Isolate_ptr_72_3c72b::<Context>(
                    Context::previous((*this).context_.internal_op_arrow_const_e867b().op_arrow()),
                    (*this).isolate_,
                );
            }
            (*this).current_scope_index_ = -1;
        } else if Self::HasScope(this) {
            Self::AdvanceScope(this);
        } else {
            Self::AdvanceContext(this);
        }
        Self::UnwrapEvaluationContext(this);
        if leaving_closure {
            (*this).function_ = Handle::<JSFunction>::new();
        }
    }

    /// Return the type of the current scope.
    pub unsafe fn Type(this: *const Self) -> ScopeIterator_ScopeType {
        if Self::HasScope(this) {
            match DebugScriptScope::scope_type(&Self::current_scope(this)) {
                FUNCTION_SCOPE => {
                    return if Self::InInnerScope(this) { Self::ScopeTypeLocal } else { Self::ScopeTypeClosure };
                }
                MODULE_SCOPE => return Self::ScopeTypeModule,
                SCRIPT_SCOPE | REPL_MODE_SCOPE => return Self::ScopeTypeScript,
                WITH_SCOPE => return Self::ScopeTypeWith,
                CATCH_SCOPE => return Self::ScopeTypeCatch,
                BLOCK_SCOPE | CLASS_SCOPE => return Self::ScopeTypeBlock,
                EVAL_SCOPE => {
                    return if Self::InInnerScope(this) { Self::ScopeTypeEval } else { Self::ScopeTypeClosure };
                }
                SHADOW_REALM_SCOPE => {
                    // TODO(v8:11989): New ScopeType for ShadowRealms?
                    return Self::ScopeTypeScript;
                }
                _ => {}
            }
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        if IsNativeContext_Tagged_HeapObject((*this).context_.internal_op_deref_const_a21ff().base) {
            // If we are at the native context and have not yet seen script scope,
            // fake it.
            return if (*this).seen_script_scope_ { Self::ScopeTypeGlobal } else { Self::ScopeTypeScript };
        }
        if Context::IsFunctionContext((*this).context_.internal_op_arrow_const_e867b().op_arrow())
            || Context::IsEvalContext((*this).context_.internal_op_arrow_const_e867b().op_arrow())
            || Context::IsDebugEvaluateContext((*this).context_.internal_op_arrow_const_e867b().op_arrow())
        {
            return Self::ScopeTypeClosure;
        }
        if Context::IsCatchContext((*this).context_.internal_op_arrow_const_e867b().op_arrow()) {
            return Self::ScopeTypeCatch;
        }
        if Context::IsBlockContext((*this).context_.internal_op_arrow_const_e867b().op_arrow()) {
            return Self::ScopeTypeBlock;
        }
        if Context::IsModuleContext((*this).context_.internal_op_arrow_const_e867b().op_arrow()) {
            return Self::ScopeTypeModule;
        }
        if Context::IsScriptContext((*this).context_.internal_op_arrow_const_e867b().op_arrow()) {
            return Self::ScopeTypeScript;
        }
        Self::ScopeTypeWith
    }

    /// Return the JavaScript object with the content of the current scope.
    pub unsafe fn ScopeObject(this: *mut Self, mode: ScopeIterator_Mode) -> Handle<JSObject> {
        let type_ = Self::Type(this);
        if type_ == Self::ScopeTypeGlobal {
            return Handle::<JSObject>::new_T_172::<JSGlobalProxy>(internal_handle_T_Isolate_ptr_72_3c72b::<
                JSGlobalProxy,
            >(
                Context::global_proxy((*this).context_.internal_op_arrow_const_e867b().op_arrow()),
                (*this).isolate_,
            ));
        }
        if type_ == Self::ScopeTypeWith {
            return Self::WithContextExtension(this);
        }
        let scope = Factory::NewSlowJSObjectWithNullProto(Isolate::factory((*this).isolate_));
        let visitor = ScopeIterator_ScopeObject_Lambda { this_: this, scope };
        {
            rt::temp!(t_1, __Cr_function_fn_a6b8c);
            __Cr_function_fn_a6b8c::__Cr_ctor_Lambda_void_Lambda_647_704af(t_1.p(), visitor);
            Self::VisitScope(this, t_1.live(), mode);
        }
        scope
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopeIterator_ScopeObject_Lambda {
    pub this_: *mut ScopeIterator,
    pub scope: Handle<JSObject>,
}

impl ScopeIterator_ScopeObject_Lambda {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        name: DirectHandle<String_>,
        value: DirectHandle<Object>,
        scope_type: ScopeIterator_ScopeType,
    ) -> bool {
        if IsOptimizedOut(value.internal_op_deref_const_1a7e3()) {
            JSObject::SetAccessor(
                DirectHandle::<JSObject>::internal_new_T_674_f08ef((*this).scope),
                DirectHandle::<Name>::new_T_669::<String_>(name),
                DirectHandle::<AccessorInfo>::internal_new_T_674_f08ef(Factory::value_unavailable_accessor(
                    Isolate::factory((*(*this).this_).isolate_),
                )),
                NONE,
            )
            .Check();
        } else if IsTdzHole(value.internal_op_deref_const_1a7e3()) {
            let is_overriden_repl_let = scope_type == ScopeIterator::ScopeTypeScript
                && JSReceiver::HasOwnProperty_DirectHandle_Name(
                    (*(*this).this_).isolate_,
                    DirectHandle::<JSReceiver>::internal_new_T_674_84c5b::<JSObject>((*this).scope),
                    DirectHandle::<Name>::new_T_669::<String_>(name),
                )
                .FromMaybe(&true);
            if !is_overriden_repl_let {
                // We also use the hole to represent overridden let-declarations via
                // REPL mode in a script context. Don't install the unavailable accessor
                // in that case.
                JSObject::SetAccessor(
                    DirectHandle::<JSObject>::internal_new_T_674_f08ef((*this).scope),
                    DirectHandle::<Name>::new_T_669::<String_>(name),
                    DirectHandle::<AccessorInfo>::internal_new_T_674_f08ef(Factory::value_unavailable_accessor(
                        Isolate::factory((*(*this).this_).isolate_),
                    )),
                    NONE,
                )
                .Check();
            }
        } else {
            // Overwrite properties. Sometimes names in the same scope can collide,
            // e.g. with extension objects introduced via local eval.
            JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl(
                (*(*this).this_).isolate_,
                DirectHandle::<JSReceiver>::internal_new_T_674_84c5b::<JSObject>((*this).scope),
                DirectHandle::<Name>::new_T_669::<String_>(name),
                value,
                v8_Just_T_148_b0ff5::<ShouldThrow>(kDontThrow),
            )
            .Check();
        }
        false
    }
}

impl ScopeIterator {
    /// Helper functions.
    pub unsafe fn VisitScope(this: *const Self, visitor: *const __Cr_function_fn_a6b8c, mode: ScopeIterator_Mode) {
        match Self::Type(this) {
            Self::ScopeTypeLocal
            | Self::ScopeTypeClosure
            | Self::ScopeTypeCatch
            | Self::ScopeTypeBlock
            | Self::ScopeTypeEval => {
                Self::VisitLocalScope(this, visitor, mode, Self::Type(this));
            }
            Self::ScopeTypeModule => {
                if Self::HasScope(this) {
                    Self::VisitLocalScope(this, visitor, mode, Self::Type(this));
                    return;
                }
                Self::VisitModuleScope(this, visitor);
            }
            Self::ScopeTypeScript => {
                Self::VisitScriptScope(this, visitor);
            }
            Self::ScopeTypeWith | Self::ScopeTypeGlobal => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
    }

    /// Set variable value and return true on success.
    pub unsafe fn SetVariableValue(this: *mut Self, mut name: Handle<String_>, value: DirectHandle<Object>) -> bool {
        name = Factory::InternalizeString_String_(Isolate::factory((*this).isolate_), name);
        // Synthetic variables are compiler-introduced and not exposed to the user, so
        // they may carry values outside the JSAny type and must not be overwritten.
        if ScopeInfo::VariableIsSynthetic(name.internal_op_deref_const_a21ff()) {
            return false;
        }
        match Self::Type(this) {
            Self::ScopeTypeGlobal | Self::ScopeTypeWith => {}
            Self::ScopeTypeEval | Self::ScopeTypeBlock | Self::ScopeTypeCatch | Self::ScopeTypeModule => {
                if Self::HasScope(this) {
                    if Self::SetLocalVariableValue(this, DirectHandle::<String_>::internal_new_T_674_f08ef(name), value)
                    {
                        return true;
                    }
                } else {
                    if Self::Type(this) == Self::ScopeTypeModule
                        && Self::SetModuleVariableValue(
                            this,
                            DirectHandle::<String_>::internal_new_T_674_f08ef(name),
                            value,
                        )
                    {
                        return true;
                    }
                    if Self::SetContextVariableValue(
                        this,
                        DirectHandle::<String_>::internal_new_T_674_f08ef(name),
                        value,
                    ) {
                        return true;
                    }
                }
                // The varblock scope of a sloppy function with non-simple parameters
                // can hold eval-introduced variables on its context extension object.
                // Mirror VisitLocalScope, which lists them.
                if Self::HasContext(this)
                    && ScopeInfo::SloppyEvalCanExtendVars(
                        Context::scope_info((*this).context_.internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
                    )
                {
                    return Self::SetContextExtensionValue(
                        this,
                        DirectHandle::<String_>::internal_new_T_674_f08ef(name),
                        value,
                    );
                }
                return false;
            }
            Self::ScopeTypeLocal | Self::ScopeTypeClosure => {
                if Self::HasScope(this) {
                    if Self::SetLocalVariableValue(this, DirectHandle::<String_>::internal_new_T_674_f08ef(name), value)
                    {
                        return true;
                    }
                    if !Self::HasContext(this) {
                        return false;
                    }
                } else if Self::SetContextVariableValue(
                    this,
                    DirectHandle::<String_>::internal_new_T_674_f08ef(name),
                    value,
                ) {
                    return true;
                }
                // The above functions only set variables statically declared in the
                // function. There may be eval-introduced variables. Check them in
                // SetContextExtensionValue.
                return Self::SetContextExtensionValue(
                    this,
                    DirectHandle::<String_>::internal_new_T_674_f08ef(name),
                    value,
                );
            }
            Self::ScopeTypeScript => {
                return Self::SetScriptVariableValue(
                    this,
                    DirectHandle::<String_>::internal_new_T_674_f08ef(name),
                    value,
                );
            }
            _ => {}
        }
        false
    }

    pub unsafe fn ClosureScopeHasThisReference(this: *const Self) -> bool {
        // closure_scope_index_ can be -1 if parsing failed.
        (*this).closure_scope_index_ != -1
            && !DebugScriptScope::has_this_declaration(&Self::closure_scope(this))
            && DebugScriptScope::has_this_reference(&Self::closure_scope(this))
    }

    pub unsafe fn GetSourcePosition(this: *const Self) -> i32 {
        if !(*this).frame_inspector_.is_null() {
            FrameInspector::GetSourcePosition((*this).frame_inspector_)
        } else {
            SharedFunctionInfo::EnsureSourcePositionsAvailable(
                (*this).isolate_,
                internal_direct_handle_T_Isolate_ptr_140_6c2a3::<SharedFunctionInfo>(
                    JSFunction::shared(
                        JSGeneratorObject::function((*this).generator_.internal_op_arrow_const_e867b().op_arrow())
                            .op_arrow(),
                    ),
                    (*this).isolate_,
                ),
            );
            JSGeneratorObject::source_position((*this).generator_.internal_op_arrow_const_e867b().op_arrow())
        }
    }

    /// Checks whether a local/register slot is currently in its temporal dead
    /// zone. When hole-initialization bytecodes are elided
    /// (var.is_hole_initialization_elided), this uses the static source position
    /// heuristic (GetSourcePosition() <= var.initializer_position). Note:
    /// 1. Switch statements: ParserBase::ParseSwitchStatement forces hole
    ///    initialization for all lexical locals in a switch scope so
    ///    var.is_hole_initialization_elided is false and bytecode always emits
    ///    explicit LdaTdzHole at scope entry. Uninitialized switch locals
    ///    therefore always hold an actual TdzHole, and an `undefined` runtime
    ///    value is always an initialized value.
    /// 2. Multi-binding destructuring: When hole initialization is elided,
    ///    IsLocalInTdz intentionally uses the lightweight static
    ///    GetSourcePosition() <= var.initializer_position heuristic rather than
    ///    scanning bytecode. For multi-binding destructuring patterns (e.g.
    ///    `let [a, b = (debugger, 2)] = [undefined]`), the parser assigns the end
    ///    position of the entire declaration to all bindings in the pattern, so
    ///    earlier bindings initialized to `undefined` conservatively appear as
    ///    unavailable until the declaration finishes. This is working as
    ///    intended.
    pub unsafe fn IsLocalInTdz(this: *const Self, var: *const DebugVariableInfo, value: Tagged_Object) -> bool {
        if IsTheHole(value) || IsTdzHole(value) {
            return true;
        }
        // When hole initialization is elided (var.is_hole_initialization_elided),
        // the stack register holds `undefined` before the declaration runs instead
        // of an actual TdzHole. In that case we intentionally use the lightweight
        // static GetSourcePosition() <= var.initializer_position heuristic rather
        // than scanning BytecodeArray and SourcePositionTable in the debugger. In
        // multi-binding destructuring declarations (`let [a, b = (debugger, 2)] =
        // [undefined]`), ParserBase::ParseVariableDeclarations assigns the end
        // position of the entire declaration as initializer_position for all
        // bindings in the pattern, so earlier bindings initialized to `undefined`
        // conservatively appear unavailable (<value unavailable>) on read-side
        // scope inspection while paused mid-declaration until the declaration
        // finishes. We consider this edge case working as intended.
        if (*var).is_hole_initialization_elided
            && IsUndefined(value)
            && (*var).initializer_position != kNoSourcePosition
            && Self::GetSourcePosition(this) != kNoSourcePosition
            && Self::GetSourcePosition(this) <= (*var).initializer_position
        {
            return true;
        }
        false
    }

    pub unsafe fn VisitScriptScope(this: *const Self, visitor: *const __Cr_function_fn_a6b8c) {
        let script_contexts = DirectHandle::<ScriptContextTable>::internal_new_T_Isolate_ptr_439a9(
            Context::script_context_table(
                Context::native_context((*this).context_.internal_op_arrow_const_e867b().op_arrow()).op_arrow()
                    as *const Context,
            ),
            (*this).isolate_,
        );
        // Skip the first script since that just declares 'this'.
        let len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut ScriptContextTable::length(
            script_contexts.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            kAcquireLoad,
        ));
        for i in 1..len {
            let context = DirectHandle::<Context>::internal_new_T_Isolate_ptr_439a9(
                ScriptContextTable::get(script_contexts.op_arrow().internal_op_arrow_const_e867b().op_arrow(), i),
                (*this).isolate_,
            );
            let scope_info = DirectHandle::<ScopeInfo>::internal_new_T_Isolate_ptr_439a9(
                Context::scope_info(context.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                (*this).isolate_,
            );
            if Self::VisitContextLocals(this, visitor, scope_info, context, Self::ScopeTypeScript) {
                return;
            }
        }
    }

    pub unsafe fn VisitModuleScope(this: *const Self, visitor: *const __Cr_function_fn_a6b8c) {
        let scope_info = DirectHandle::<ScopeInfo>::internal_new_T_Isolate_ptr_439a9(
            Context::scope_info((*this).context_.internal_op_arrow_const_e867b().op_arrow()),
            (*this).isolate_,
        );
        if Self::VisitContextLocals(
            this,
            visitor,
            scope_info,
            DirectHandle::<Context>::internal_new_T_674_f08ef((*this).context_),
            Self::ScopeTypeModule,
        ) {
            return;
        }
        let module_variable_count =
            ScopeInfo::ModuleVariableCount(scope_info.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        let module = DirectHandle::<SourceTextModule>::internal_new_T_Isolate_ptr_439a9(
            Context::module((*this).context_.internal_op_arrow_const_e867b().op_arrow()),
            (*this).isolate_,
        );
        for i in 0..module_variable_count {
            let mut index: i32 = 0;
            let mut raw_name = internal_Tagged_c3d49::<String_, Tagged_HeapObject>::new();
            ScopeInfo::ModuleVariable(
                scope_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                i,
                &raw mut raw_name,
                &raw mut index,
                std::ptr::null_mut::<VariableMode>(),
                std::ptr::null_mut::<InitializationFlag>(),
                std::ptr::null_mut::<MaybeAssignedFlag>(),
                std::ptr::null_mut::<i32>(),
            );
            if ScopeInfo::VariableIsSynthetic(raw_name) {
                continue;
            }
            let name = internal_handle_T_Isolate_ptr_72_3c72b::<String_>(raw_name, (*this).isolate_);
            let value = SourceTextModule::LoadVariable((*this).isolate_, module, index);
            if __Cr_function_fn_a6b8c::call(
                visitor,
                DirectHandle::<String_>::internal_new_T_674_f08ef(name),
                DirectHandle::<Object>::internal_new_T_674_f08ef(value),
                Self::ScopeTypeModule,
            ) {
                return;
            }
        }
    }

    pub unsafe fn VisitContextLocals(
        this: *const Self,
        visitor: *const __Cr_function_fn_a6b8c,
        scope_info: DirectHandle<ScopeInfo>,
        context: DirectHandle<Context>,
        scope_type: ScopeIterator_ScopeType,
    ) -> bool {
        // Fill all context locals to the context extension.
        let range_1 = ScopeInfo::IterateLocalNames(scope_info);
        let mut begin_1 =
            ScopeInfo_LocalNamesRange::<DirectHandle<ScopeInfo>>::internal_begin_const_61a4a(&raw const range_1);
        let end_1 = ScopeInfo_LocalNamesRange::<DirectHandle<ScopeInfo>>::internal_end_const_7bf7f(&raw const range_1);
        while op_ne::<DirectHandle<ScopeInfo>>(begin_1, end_1) {
            'next: {
                let it = ScopeInfo_LocalNamesRange_Iterator_::<DirectHandle<ScopeInfo>>::op_deref(&raw const begin_1);
                let name = Handle::<String_>::internal_new_T_Isolate_ptr_8d6f3(
                    ScopeInfo_LocalNamesRange_Iterator_::<DirectHandle<ScopeInfo>>::internal_name_const_f27d8(it),
                    (*this).isolate_,
                );
                if ScopeInfo::VariableIsSynthetic(name.internal_op_deref_const_a21ff()) {
                    break 'next;
                }
                let context_index =
                    ScopeInfo::ContextHeaderLength(scope_info.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                        .wrapping_add(
                            ScopeInfo_LocalNamesRange_Iterator_::<DirectHandle<ScopeInfo>>::internal_index_const_911ea(
                                it,
                            ),
                        );
                let value = indirect_handle_Isolate_ptr::<Object>(
                    Context::Get(context, context_index, (*this).isolate_),
                    (*this).isolate_,
                );
                if __Cr_function_fn_a6b8c::call(
                    visitor,
                    DirectHandle::<String_>::internal_new_T_674_f08ef(name),
                    DirectHandle::<Object>::internal_new_T_674_f08ef(value),
                    scope_type,
                ) {
                    return true;
                }
            }
            ScopeInfo_LocalNamesRange_Iterator_::<DirectHandle<ScopeInfo>>::internal_op_inc_96c5c(&raw mut begin_1);
        }
        false
    }

    pub unsafe fn VisitLocals(
        this: *const Self,
        visitor: *const __Cr_function_fn_a6b8c,
        mode: ScopeIterator_Mode,
        scope_type: ScopeIterator_ScopeType,
    ) -> bool {
        if mode == scope_iterator_mode::STACK && DebugScriptScope::has_this_declaration(&Self::current_scope(this)) {
            // TODO(bmeurer): We should refactor the general variable lookup
            // around "this", since the current way is rather hacky when the
            // receiver is context-allocated.
            let mut parts = DebugScriptScope::receiver_info(&Self::current_scope(this));
            let this_alloc = __Cr_get_T_610_8d36b::<VariableAllocationInfo, i32>(&raw mut parts);
            let this_index = __Cr_get_T_610_04e97::<VariableAllocationInfo, i32>(&raw mut parts);
            let receiver: Handle<Object> = if *this_alloc == variable_allocation_info::CONTEXT {
                handle_Object(
                    Context::GetNoCell((*this).context_.internal_op_arrow_const_e867b().op_arrow(), *this_index),
                    (*this).isolate_,
                )
            } else if (*this).frame_inspector_.is_null() {
                Handle::<Object>::new_T_172::<JSAny>(internal_handle_T_Isolate_ptr_72_a2e4f::<JSAny>(
                    JSGeneratorObject::receiver((*this).generator_.internal_op_arrow_const_e867b().op_arrow()),
                    (*this).isolate_,
                ))
            } else {
                FrameInspector::GetReceiver((*this).frame_inspector_)
            };
            if __Cr_function_fn_a6b8c::call(
                visitor,
                DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_this_string_85240(
                        Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>
                    ),
                ),
                DirectHandle::<Object>::internal_new_T_674_f08ef(receiver),
                scope_type,
            ) {
                return true;
            }
        }
        if DebugScriptScope::has_function_variable(&Self::current_scope(this)) {
            let mut parts_2 = DebugScriptScope::function_variable_info(&Self::current_scope(this));
            let fn_alloc = __Cr_get_T_610_8d36b::<VariableAllocationInfo, i32>(&raw mut parts_2);
            let fn_index = __Cr_get_T_610_04e97::<VariableAllocationInfo, i32>(&raw mut parts_2);
            if mode != scope_iterator_mode::STACK || *fn_alloc != variable_allocation_info::CONTEXT {
                let name = DirectHandle::<String_>::internal_new_T_Isolate_ptr_439a9(
                    internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_new_T_768_2b277::<InternalizedString>(
                        DebugScriptScope::function_variable_name(&Self::current_scope(this)),
                    ),
                    (*this).isolate_,
                );
                let function_value: Handle<Object> = if Self::InInnerScope(this) {
                    Handle::<Object>::new_T_172::<JSFunction>(if (*this).frame_inspector_.is_null() {
                        (*this).function_
                    } else {
                        FrameInspector::GetFunction((*this).frame_inspector_)
                    })
                } else if *fn_alloc == variable_allocation_info::CONTEXT && Self::HasContext(this) {
                    let _cmp = CmpLTImpl_u32_u32(
                        *fn_index as u32,
                        Context::length((*this).context_.internal_op_arrow_const_e867b().op_arrow()) as u32,
                    );
                    rt::check!(
                        _cmp,
                        V8_Fatal,
                        c"static_cast<unsigned>(fn_index) < static_cast<unsigned>(context_->length())"
                    );
                    indirect_handle_Isolate_ptr::<Object>(
                        Context::Get(
                            DirectHandle::<Context>::internal_new_T_674_f08ef((*this).context_),
                            *fn_index,
                            (*this).isolate_,
                        ),
                        (*this).isolate_,
                    )
                } else {
                    Handle::<Object>::new_T_172::<OptimizedOut>(FactoryBase::<Factory>::internal_optimized_out_aef14(
                        Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>,
                    ))
                };
                if __Cr_function_fn_a6b8c::call(
                    visitor,
                    name,
                    DirectHandle::<Object>::internal_new_T_674_f08ef(function_value),
                    scope_type,
                ) {
                    return true;
                }
            }
        }
        let scope = Self::current_scope(this);
        let mut parts_3 = DebugScriptScope::arguments_info(&raw const scope);
        let args_alloc = __Cr_get_T_610_8d36b::<VariableAllocationInfo, i32>(&raw mut parts_3);
        let args_index = __Cr_get_T_610_04e97::<VariableAllocationInfo, i32>(&raw mut parts_3);
        let mut i: i32 = 0;
        while i < DebugScriptScope::variable_count(&raw const scope) {
            'next: {
                let var = DebugScriptScope::variable(&raw const scope, i);
                // Create a handle for the name right away: computing the value below can
                // allocate (e.g. Context::Get boxing a double ContextCell), and the GC may
                // move the string.
                let name =
                    DirectHandle::<InternalizedString>::internal_new_T_Isolate_ptr_439a9(var.name, (*this).isolate_);
                if var.is_synthetic {
                    // We want to materialize "new.target" for debug-evaluate.
                    if mode != scope_iterator_mode::STACK
                        || !String_::Equals(
                            name.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const String_,
                            internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_new_T_768_2b277::<
                                InternalizedString,
                            >(
                                FactoryBase::<Factory>::internal_dot_new_target_string_ea579(Isolate::factory(
                                    (*this).isolate_,
                                )
                                    as *mut FactoryBase<Factory>)
                                .internal_op_deref_const_a21ff(),
                            ),
                        )
                    {
                        break 'next;
                    }
                }
                let mut index = var.index;
                let mut value = Handle::<Object>::new();
                match var.location {
                    LOOKUP => {
                        rt::fatal!(V8_Fatal, c"unreachable code");
                    }
                    // REPL declared variables are ignored for now.
                    REPL_GLOBAL | UNALLOCATED => break 'next,
                    PARAMETER => {
                        if !Self::InInnerScope(this) {
                            value = Handle::<Object>::new_T_172::<OptimizedOut>(
                                FactoryBase::<Factory>::internal_optimized_out_aef14(
                                    Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>,
                                ),
                            );
                        } else if (*this).frame_inspector_.is_null() {
                            // Get the variable from the suspended generator.
                            let parameters_and_registers = JSGeneratorObject::parameters_and_registers(
                                (*this).generator_.internal_op_arrow_const_e867b().op_arrow(),
                            );
                            let _cmp = CmpGEImpl_i32_i32(index, 0);
                            rt::check!(_cmp, V8_Fatal, c"index >= 0");
                            let _cmp = CmpLTImpl_u32_u32(
                                index as u32,
                                *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
                                    parameters_and_registers.op_arrow() as *const FixedArrayBase,
                                )),
                            );
                            rt::check!(
                                _cmp,
                                V8_Fatal,
                                c"static_cast<uint32_t>(index) < parameters_and_registers->ulength().value()"
                            );
                            value = handle_Object(
                                TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                                    parameters_and_registers.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                                    index as u32,
                                ),
                                (*this).isolate_,
                            );
                        } else if var.is_receiver {
                            value = FrameInspector::GetReceiver((*this).frame_inspector_);
                        } else {
                            let frame = Self::GetFrame(this);
                            if JavaScriptFrame::is_unoptimized(frame) {
                                let _cmp = CmpGEImpl_i32_i32(index, 0);
                                rt::check!(_cmp, V8_Fatal, c"index >= 0");
                                let _cmp = CmpLTImpl_u32_u32(
                                    index as u32,
                                    JavaScriptFrame::GetActualArgumentCount(frame).max(((**(frame
                                        as *const *const CommonFrameWithJSLinkage_vtable))
                                        .ComputeParametersCount)(
                                        frame as *const CommonFrameWithJSLinkage,
                                    )),
                                );
                                rt::check!(_cmp, V8_Fatal, c"static_cast<uint32_t>(index) < std::max(frame->GetActualArgumentCount(), frame->ComputeParametersCount())");
                            }
                            value = FrameInspector::GetParameter((*this).frame_inspector_, index);
                        }
                    }
                    LOCAL => {
                        if !Self::InInnerScope(this) {
                            value = Handle::<Object>::new_T_172::<OptimizedOut>(
                                FactoryBase::<Factory>::internal_optimized_out_aef14(
                                    Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>,
                                ),
                            );
                        } else if (*this).frame_inspector_.is_null() {
                            // Get the variable from the suspended generator.
                            let parameters_and_registers = JSGeneratorObject::parameters_and_registers(
                                (*this).generator_.internal_op_arrow_const_e867b().op_arrow(),
                            );
                            let parameter_count = ScopeInfo::ParameterCount(
                                SharedFunctionInfo::scope_info(
                                    JSFunction::shared((*this).function_.internal_op_arrow_const_e867b().op_arrow())
                                        .op_arrow(),
                                )
                                .op_arrow(),
                            );
                            index = index.wrapping_add(parameter_count);
                            let _cmp = CmpGEImpl_i32_i32(index, 0);
                            rt::check!(_cmp, V8_Fatal, c"index >= 0");
                            let _cmp = CmpLTImpl_u32_u32(
                                index as u32,
                                *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
                                    parameters_and_registers.op_arrow() as *const FixedArrayBase,
                                )),
                            );
                            rt::check!(
                                _cmp,
                                V8_Fatal,
                                c"static_cast<uint32_t>(index) < parameters_and_registers->ulength().value()"
                            );
                            value = handle_Object(
                                TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                                    parameters_and_registers.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                                    index as u32,
                                ),
                                (*this).isolate_,
                            );
                            if Self::IsLocalInTdz(this, &raw const var, value.internal_op_deref_const_2e33d()) {
                                value = Handle::<Object>::new_T_172::<TdzHole>(
                                    FactoryBase::<Factory>::internal_tdz_hole_value_5b974(Isolate::factory(
                                        (*this).isolate_,
                                    )
                                        as *mut FactoryBase<Factory>),
                                );
                            }
                        } else {
                            let frame = Self::GetFrame(this);
                            if JavaScriptFrame::is_unoptimized(frame) {
                                let _cmp = CmpGEImpl_i32_i32(index, 0);
                                rt::check!(_cmp, V8_Fatal, c"index >= 0");
                                let _cmp = CmpLTImpl_i32_i32(
                                    index,
                                    CommonFrame::ComputeExpressionsCount(frame as *const CommonFrame),
                                );
                                rt::check!(_cmp, V8_Fatal, c"index < frame->ComputeExpressionsCount()");
                            }
                            value = FrameInspector::GetExpression((*this).frame_inspector_, index);
                            if IsOptimizedOut(value.internal_op_deref_const_2e33d()) {
                                // We'll rematerialize this later.
                                if *args_alloc == variable_allocation_info::STACK && *args_index == var.index {
                                    break 'next;
                                }
                            } else if Self::IsLocalInTdz(this, &raw const var, value.internal_op_deref_const_2e33d()) {
                                // Variables that are `undefined` could also mean an elided hole
                                // write. We explicitly check the static scope information if we
                                // are currently stopped before the variable is actually initialized
                                // which means we are in the middle of that var's TDZ.
                                value = Handle::<Object>::new_T_172::<TdzHole>(
                                    FactoryBase::<Factory>::internal_tdz_hole_value_5b974(Isolate::factory(
                                        (*this).isolate_,
                                    )
                                        as *mut FactoryBase<Factory>),
                                );
                            }
                        }
                    }
                    CONTEXT => 'switch: {
                        if mode == scope_iterator_mode::STACK {
                            break 'next;
                        }
                        if !Self::HasContext(this) {
                            // If the context was not yet pushed we report the variable as
                            // unavailable.
                            value = Handle::<Object>::new_T_172::<TdzHole>(
                                FactoryBase::<Factory>::internal_tdz_hole_value_5b974(
                                    Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>,
                                ),
                            );
                            break 'switch;
                        }
                        // Context::get() only DCHECKs the index. Make sure a context that is
                        // out of sync with the parsed scope can't cause an out-of-bounds read.
                        let _cmp = CmpLTImpl_u32_u32(
                            index as u32,
                            Context::length((*this).context_.internal_op_arrow_const_e867b().op_arrow()) as u32,
                        );
                        rt::check!(
                            _cmp,
                            V8_Fatal,
                            c"static_cast<unsigned>(index) < static_cast<unsigned>(context_->length())"
                        );
                        value = indirect_handle_Isolate_ptr::<Object>(
                            Context::Get(
                                DirectHandle::<Context>::internal_new_T_674_f08ef((*this).context_),
                                index,
                                (*this).isolate_,
                            ),
                            (*this).isolate_,
                        );
                    }
                    MODULE => {
                        if mode == scope_iterator_mode::STACK {
                            break 'next;
                        }
                        // if (var->IsExport()) continue;
                        let module = DirectHandle::<SourceTextModule>::internal_new_T_Isolate_ptr_439a9(
                            Context::module((*this).context_.internal_op_arrow_const_e867b().op_arrow()),
                            (*this).isolate_,
                        );
                        value = SourceTextModule::LoadVariable((*this).isolate_, module, var.index);
                    }
                    _ => {}
                }
                if __Cr_function_fn_a6b8c::call(
                    visitor,
                    DirectHandle::<String_>::new_T_669::<InternalizedString>(name),
                    DirectHandle::<Object>::internal_new_T_674_f08ef(value),
                    scope_type,
                ) {
                    return true;
                }
            }
            i = i.wrapping_add(1);
        }
        false
    }

    /// Retrieve the with-context extension object. If the extension object is
    /// a proxy, return an empty object.
    pub unsafe fn WithContextExtension(this: *mut Self) -> Handle<JSObject> {
        rt::check!(
            Context::IsWithContext((*this).context_.internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"context_->IsWithContext()"
        );
        if !IsJSObject_Tagged_HeapObject(
            Context::extension_receiver((*this).context_.internal_op_arrow_const_e867b().op_arrow()).base,
        ) {
            return Factory::NewSlowJSObjectWithNullProto(Isolate::factory((*this).isolate_));
        }
        internal_handle_T_Isolate_ptr_72_3c72b::<JSObject>(
            internal_Cast_T_SourceLocation_520_d1ea1::<JSReceiver, JSObject>(
                Context::extension_receiver((*this).context_.internal_op_arrow_const_e867b().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            (*this).isolate_,
        )
    }

    /// Create a plain JSObject which materializes the block scope for the specified
    /// block context.
    pub unsafe fn VisitLocalScope(
        this: *const Self,
        visitor: *const __Cr_function_fn_a6b8c,
        mode: ScopeIterator_Mode,
        scope_type: ScopeIterator_ScopeType,
    ) {
        if Self::HasScope(this) {
            if Self::VisitLocals(this, visitor, mode, scope_type) {
                return;
            }
            if mode == scope_iterator_mode::STACK && Self::Type(this) == Self::ScopeTypeLocal {
                // Hide |this| in arrow functions that may be embedded in other functions
                // but don't force |this| to be context-allocated. Otherwise we'd find the
                // wrong |this| value.
                if !DebugScriptScope::has_this_declaration(&Self::closure_scope(this))
                    && !DebugScriptScope::has_this_reference(&Self::closure_scope(this))
                {
                    if __Cr_function_fn_a6b8c::call(
                        visitor,
                        DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                            FactoryBase::<Factory>::internal_this_string_85240(
                                Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>
                            ),
                        ),
                        DirectHandle::<Object>::internal_new_T_674_84c5b::<Undefined>(
                            FactoryBase::<Factory>::internal_undefined_value_cd139(
                                Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>
                            ),
                        ),
                        scope_type,
                    ) {
                        return;
                    }
                }
                // Add |arguments| to the function scope even if it wasn't used.
                // Currently we don't yet support materializing the arguments object of
                // suspended generators. We'd need to read the arguments out from the
                // suspended generator rather than from an activation as
                // FunctionGetArguments does.
                if !(*this).frame_inspector_.is_null() && !DebugScriptScope::is_arrow_scope(&Self::closure_scope(this))
                {
                    let mut parts = DebugScriptScope::arguments_info(&Self::closure_scope(this));
                    let args_alloc = __Cr_get_T_610_8d36b::<VariableAllocationInfo, i32>(&raw mut parts);
                    let args_index = __Cr_get_T_610_04e97::<VariableAllocationInfo, i32>(&raw mut parts);
                    let mut arguments_optimized_out = false;
                    if *args_alloc == variable_allocation_info::NONE {
                        let mut i: i32 = 0;
                        while i < DebugScriptScope::variable_count(&Self::closure_scope(this)) {
                            let var = DebugScriptScope::variable(&Self::closure_scope(this), i);
                            if var.name.base.base.op_eq::<1>(
                                FactoryBase::<Factory>::internal_arguments_string_77a9c(Isolate::factory(
                                    (*this).isolate_,
                                )
                                    as *mut FactoryBase<Factory>)
                                .internal_op_deref_const_a21ff()
                                .base
                                .base,
                            ) {
                                if var.mode == variable_mode::kVar && var.location == UNALLOCATED {
                                    arguments_optimized_out = true;
                                }
                                break;
                            }
                            i = i.wrapping_add(1);
                        }
                    }
                    let frame = Self::GetFrame(this);
                    if !arguments_optimized_out && *args_alloc == variable_allocation_info::STACK {
                        if JavaScriptFrame::is_unoptimized(frame) {
                            let _cmp = CmpGEImpl_i32_i32(*args_index, 0);
                            rt::check!(_cmp, V8_Fatal, c"args_index >= 0");
                            let _cmp = CmpLTImpl_i32_i32(
                                *args_index,
                                CommonFrame::ComputeExpressionsCount(frame as *const CommonFrame),
                            );
                            rt::check!(_cmp, V8_Fatal, c"args_index < frame->ComputeExpressionsCount()");
                        }
                        arguments_optimized_out = IsOptimizedOut(
                            FrameInspector::GetExpression((*this).frame_inspector_, *args_index)
                                .internal_op_deref_const_2e33d(),
                        );
                    }
                    if arguments_optimized_out {
                        let arguments = Accessors::FunctionGetArguments(
                            frame,
                            FrameInspector::inlined_frame_index((*this).frame_inspector_),
                        );
                        if __Cr_function_fn_a6b8c::call(
                            visitor,
                            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                                FactoryBase::<Factory>::internal_arguments_string_77a9c(Isolate::factory(
                                    (*this).isolate_,
                                )
                                    as *mut FactoryBase<Factory>),
                            ),
                            DirectHandle::<Object>::internal_new_T_674_84c5b::<JSObject>(arguments),
                            scope_type,
                        ) {
                            return;
                        }
                    }
                }
            }
        } else {
            let scope_info = DirectHandle::<ScopeInfo>::internal_new_T_Isolate_ptr_439a9(
                Context::scope_info((*this).context_.internal_op_arrow_const_e867b().op_arrow()),
                (*this).isolate_,
            );
            if Self::VisitContextLocals(
                this,
                visitor,
                scope_info,
                DirectHandle::<Context>::internal_new_T_674_f08ef((*this).context_),
                scope_type,
            ) {
                return;
            }
        }
        if mode == scope_iterator_mode::ALL && Self::HasContext(this) {
            if !ScopeInfo::SloppyEvalCanExtendVars(
                Context::scope_info((*this).context_.internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
            ) {
                return;
            }
            if Context::extension_object((*this).context_.internal_op_arrow_const_e867b().op_arrow()).base.is_null() {
                return;
            }
            let extension = DirectHandle::<JSObject>::internal_new_T_Isolate_ptr_439a9(
                Context::extension_object((*this).context_.internal_op_arrow_const_e867b().op_arrow()),
                (*this).isolate_,
            );
            let keys = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
                KeyAccumulator::GetKeys_Isolate_ptr(
                    (*this).isolate_,
                    DirectHandle::<JSReceiver>::new_T_669::<JSObject>(extension),
                    key_collection_mode::kOwnOnly,
                    ENUMERABLE_STRINGS,
                    get_keys_conversion::kConvertToString,
                    false,
                    true,
                )
                .ToHandleChecked(),
            );
            let keys_len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
                keys.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
            ));
            for i in 0..keys_len {
                // Names of variables introduced by eval are strings.
                let key = Handle::<String_>::internal_new_T_Isolate_ptr_8d6f3(
                    internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(
                        TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                            keys.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                                as *const TaggedArrayBase_FixedArray_Object,
                            i,
                        ),
                        SourceLocation::CurrentIfDebug(),
                    ),
                    (*this).isolate_,
                );
                let value = JSReceiver::GetDataProperty_Isolate_ptr(
                    (*this).isolate_,
                    DirectHandle::<JSReceiver>::new_T_669::<JSObject>(extension),
                    DirectHandle::<Name>::internal_new_T_674_84c5b::<String_>(key),
                    StrongAlias::<AllowAllocationTag, bool>::base_new_T_68e01(true),
                );
                if __Cr_function_fn_a6b8c::call(
                    visitor,
                    DirectHandle::<String_>::internal_new_T_674_f08ef(key),
                    DirectHandle::<Object>::internal_new_T_674_f08ef(value),
                    scope_type,
                ) {
                    return;
                }
            }
        }
    }

    /// Sets the value of a local variable in the current scope.
    /// Note on TDZ handling:
    /// - Context, script, and module lexical slots never elide TdzHole
    ///   initialization, and writing over TdzHole via Context::Set would wrap a
    ///   kNotAssigned (NoCell) slot in a ContextCell (leaking a raw ContextCell to
    ///   JS).
    /// - Stack and suspended-generator VariableLocation::LOCAL registers only emit
    ///   TdzHole when a path before or across the initializer can read the
    ///   register (Variable::binding_needs_init()); otherwise TdzHole
    ///   initialization is elided and the register holds `undefined` until the
    ///   initializer runs.
    /// - Calling IsLocalInTdz here falsely rejected valid debugger writes to
    ///   already-initialized `undefined` locals (such as in switch scopes where
    ///   initializer_position is kMaxInt, or earlier bindings in multi-binding
    ///   destructuring declarations where initializer_position is the end of the
    ///   declaration).
    /// - Working as intended (WAI): While overwriting `undefined` with another
    ///   value in an elided-TDZ register via SetLocalVariableValue is
    ///   theoretically observable (e.g. to a subsequent debugger read via
    ///   VisitLocals / DebugEvaluate::Local before the initializer runs, since
    ///   IsLocalInTdz only checks IsUndefined(value)), it cannot violate VM,
    ///   compiler, deoptimization, or ContextCell invariants and is overwritten
    ///   when the initializer executes. We intentionally do not care about this
    ///   edge case and consider it working as intended.
    pub unsafe fn SetLocalVariableValue(
        this: *mut Self,
        variable_name: DirectHandle<String_>,
        new_value: DirectHandle<Object>,
    ) -> bool {
        let internalized_name =
            CheckedCast_6cb8(variable_name.internal_op_deref_const_6bcd5(), SourceLocation::CurrentIfDebug());
        let scope = Self::current_scope(this);
        let mut i: i32 = 0;
        while i < DebugScriptScope::variable_count(&raw const scope) {
            let var = DebugScriptScope::variable(&raw const scope, i);
            if var.name.base.base.op_eq::<1>(internalized_name.base.base) {
                let mut index = var.index;
                match var.location {
                    LOOKUP | UNALLOCATED => {
                        // Drop assignments to unallocated locals.
                        return false;
                    }
                    REPL_GLOBAL => {
                        // Assignments to REPL declared variables are ignored for now.
                        return false;
                    }
                    PARAMETER => {
                        if !Self::InInnerScope(this) || var.is_receiver {
                            return false;
                        }
                        if (*this).frame_inspector_.is_null() {
                            // Set the variable in the suspended generator.
                            let parameters_and_registers = DirectHandle::<FixedArray>::internal_new_T_Isolate_ptr_439a9(
                                JSGeneratorObject::parameters_and_registers(
                                    (*this).generator_.internal_op_arrow_const_e867b().op_arrow(),
                                ),
                                (*this).isolate_,
                            );
                            let _cmp = CmpGEImpl_i32_i32(index, 0);
                            rt::check!(_cmp, V8_Fatal, c"index >= 0");
                            let _cmp = CmpLTImpl_u32_u32(
                                index as u32,
                                *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
                                    parameters_and_registers.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                                        as *const FixedArrayBase,
                                )),
                            );
                            rt::check!(
                                _cmp,
                                V8_Fatal,
                                c"static_cast<uint32_t>(index) < parameters_and_registers->ulength().value()"
                            );
                            TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                                parameters_and_registers.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                                    as *mut TaggedArrayBase_FixedArray_Object,
                                index as u32,
                                new_value.internal_op_deref_const_1a7e3(),
                                kDefaultMode,
                            );
                        } else {
                            let frame = Self::GetFrame(this);
                            if !JavaScriptFrame::is_unoptimized(frame) {
                                return false;
                            }
                            JavaScriptFrame::SetParameterValue(frame, index, new_value.internal_op_deref_const_1a7e3());
                        }
                        return true;
                    }
                    LOCAL => {
                        if !Self::InInnerScope(this) {
                            return false;
                        }
                        if (*this).frame_inspector_.is_null() {
                            // Set the variable in the suspended generator.
                            let parameter_count = ScopeInfo::ParameterCount(
                                SharedFunctionInfo::scope_info(
                                    JSFunction::shared((*this).function_.internal_op_arrow_const_e867b().op_arrow())
                                        .op_arrow(),
                                )
                                .op_arrow(),
                            );
                            index = index.wrapping_add(parameter_count);
                            let parameters_and_registers = DirectHandle::<FixedArray>::internal_new_T_Isolate_ptr_439a9(
                                JSGeneratorObject::parameters_and_registers(
                                    (*this).generator_.internal_op_arrow_const_e867b().op_arrow(),
                                ),
                                (*this).isolate_,
                            );
                            let _cmp = CmpGEImpl_i32_i32(index, 0);
                            rt::check!(_cmp, V8_Fatal, c"index >= 0");
                            let _cmp = CmpLTImpl_u32_u32(
                                index as u32,
                                *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
                                    parameters_and_registers.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                                        as *const FixedArrayBase,
                                )),
                            );
                            rt::check!(
                                _cmp,
                                V8_Fatal,
                                c"static_cast<uint32_t>(index) < parameters_and_registers->ulength().value()"
                            );
                            let current_val = TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                                parameters_and_registers.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                                    as *const TaggedArrayBase_FixedArray_Object,
                                index as u32,
                            );
                            // Intentional: SetLocalVariableValue intentionally checks only
                            // actual hole values (IsTheHole / IsTdzHole) and does not call
                            // IsLocalInTdz:
                            // 1. Context, script, and module lexical slots never elide TdzHole
                            //    initialization, and writing over TdzHole via Context::Set
                            //    would wrap a kNotAssigned (NoCell) slot in a ContextCell
                            //    (leaking a raw ContextCell to JS).
                            // 2. Stack and suspended-generator VariableLocation::LOCAL
                            //    registers only emit TdzHole when a path before or across the
                            //    initializer can read the register
                            //    (Variable::binding_needs_init()); otherwise TdzHole
                            //    initialization is elided and the register holds `undefined`
                            //    until the initializer runs.
                            // 3. Calling IsLocalInTdz here falsely rejected valid debugger
                            //    writes to already-initialized `undefined` locals (such as in
                            //    switch scopes where initializer_position is kMaxInt, or
                            //    earlier bindings in multi-binding destructuring declarations
                            //    where initializer_position is the end of the declaration).
                            // 4. Working as intended (WAI): While overwriting `undefined` with
                            //    another value in an elided-TDZ register via
                            //    SetLocalVariableValue is theoretically observable (e.g. to a
                            //    subsequent debugger read via VisitLocals /
                            //    DebugEvaluate::Local before the initializer runs, since
                            //    IsLocalInTdz only checks IsUndefined(value)), it cannot
                            //    violate VM, compiler, deoptimization, or ContextCell
                            //    invariants and is overwritten when the initializer executes.
                            //    We intentionally do not care about this edge case and consider
                            //    it working as intended.
                            if IsTheHole(current_val) || IsTdzHole(current_val) {
                                return false;
                            }
                            TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                                parameters_and_registers.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                                    as *mut TaggedArrayBase_FixedArray_Object,
                                index as u32,
                                new_value.internal_op_deref_const_1a7e3(),
                                kDefaultMode,
                            );
                        } else {
                            // Set the variable on the stack.
                            let frame = Self::GetFrame(this);
                            if !JavaScriptFrame::is_unoptimized(frame) {
                                return false;
                            }
                            let _cmp = CmpGEImpl_i32_i32(index, 0);
                            rt::check!(_cmp, V8_Fatal, c"index >= 0");
                            let _cmp = CmpLTImpl_i32_i32(
                                index,
                                CommonFrame::ComputeExpressionsCount(frame as *const CommonFrame),
                            );
                            rt::check!(_cmp, V8_Fatal, c"index < frame->ComputeExpressionsCount()");
                            let current_val = DirectHandle::<Object>::internal_new_T_674_f08ef(
                                FrameInspector::GetExpression((*this).frame_inspector_, index),
                            );
                            if IsOptimizedOut(current_val.internal_op_deref_const_1a7e3()) {
                                return false;
                            }
                            // Intentional: As explained above, check only actual hole values
                            // for stack registers.
                            if IsTheHole(current_val.internal_op_deref_const_1a7e3())
                                || IsTdzHole(current_val.internal_op_deref_const_1a7e3())
                            {
                                return false;
                            }
                            CommonFrame::SetExpression(
                                frame as *mut CommonFrame,
                                index,
                                new_value.internal_op_deref_const_1a7e3(),
                            );
                        }
                        return true;
                    }
                    CONTEXT => {
                        if !Self::HasContext(this) {
                            return false;
                        }
                        // We know of at least one open bug where the context and scope chain
                        // don't match (https://crbug.com/753338).
                        // Skip the write if the context's ScopeInfo doesn't know anything
                        // about this variable.
                        let mut lookup_result = rt::room!(VariableLookupResult);
                        if ScopeInfo::ContextSlotIndex_VariableLookupResult_ptr(
                            Context::scope_info((*this).context_.internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
                            variable_name.internal_op_deref_const_6bcd5(),
                            &raw mut lookup_result,
                        ) != index
                        {
                            return false;
                        }
                        let _cmp = CmpLTImpl_u32_u32(
                            index as u32,
                            Context::length((*this).context_.internal_op_arrow_const_e867b().op_arrow()) as u32,
                        );
                        rt::check!(
                            _cmp,
                            V8_Fatal,
                            c"static_cast<unsigned>(index) < static_cast<unsigned>(context_->length())"
                        );
                        if Context::IsElementTdzHole((*this).context_.internal_op_arrow_const_e867b().op_arrow(), index)
                        {
                            return false;
                        }
                        Context::Set(
                            DirectHandle::<Context>::internal_new_T_674_f08ef((*this).context_),
                            index,
                            new_value,
                            (*this).isolate_,
                        );
                        if lookup_result.maybe_assigned_flag == kNotAssigned {
                            // Mutating a kNotAssigned context slot via the debugger invalidates
                            // compiler assumptions that kNotAssigned slots are immutable.
                            Isolate::MarkContextSlotNotAssignedIsUnreliable((*this).isolate_);
                        }
                        return true;
                    }
                    MODULE => {
                        if !Self::HasContext(this) || !DebugVariableInfo::is_export(&raw const var) {
                            return false;
                        }
                        let module = DirectHandle::<SourceTextModule>::internal_new_T_Isolate_ptr_439a9(
                            Context::module((*this).context_.internal_op_arrow_const_e867b().op_arrow()),
                            (*this).isolate_,
                        );
                        let current_val = Cell::value(
                            SourceTextModule::GetCell(
                                module.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                                var.index,
                            )
                            .op_arrow(),
                        );
                        if IsTheHole(current_val) || IsTdzHole(current_val) {
                            return false;
                        }
                        SourceTextModule::StoreVariable(module, var.index, new_value);
                        return true;
                    }
                    _ => {}
                }
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            i = i.wrapping_add(1);
        }
        false
    }

    pub unsafe fn SetContextExtensionValue(
        this: *mut Self,
        variable_name: DirectHandle<String_>,
        new_value: DirectHandle<Object>,
    ) -> bool {
        if !Context::has_extension((*this).context_.internal_op_arrow_const_e867b().op_arrow()) {
            return false;
        }
        let ext = DirectHandle::<JSObject>::internal_new_T_Isolate_ptr_439a9(
            Context::extension_object((*this).context_.internal_op_arrow_const_e867b().op_arrow()),
            (*this).isolate_,
        );
        rt::local!(it, LookupIterator);
        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_2b775(
            it,
            (*this).isolate_,
            DirectHandle::<JSAny>::new_T_669::<JSObject>(ext),
            DirectHandle::<Name>::new_T_669::<String_>(variable_name),
            LookupIterator::OWN,
        );
        let maybe = JSReceiver::HasProperty(it);
        if !Maybe::<bool>::v8_FromJust_const_fc48b(&raw const maybe) {
            return false;
        }
        rt::check!(
            Maybe::<bool>::v8_ToChecked_const_dd023(&Object::SetDataProperty(it, new_value)),
            V8_Fatal,
            c"Object::SetDataProperty(&it, new_value).ToChecked()"
        );
        true
    }

    pub unsafe fn SetContextVariableValue(
        this: *mut Self,
        variable_name: DirectHandle<String_>,
        new_value: DirectHandle<Object>,
    ) -> bool {
        let mut lookup_result = rt::room!(VariableLookupResult);
        let slot_index = ScopeInfo::ContextSlotIndex_VariableLookupResult_ptr(
            Context::scope_info((*this).context_.internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
            variable_name.internal_op_deref_const_6bcd5(),
            &raw mut lookup_result,
        );
        if slot_index < 0 {
            return false;
        }
        let _cmp = CmpLTImpl_u32_u32(
            slot_index as u32,
            Context::length((*this).context_.internal_op_arrow_const_e867b().op_arrow()) as u32,
        );
        rt::check!(_cmp, V8_Fatal, c"static_cast<unsigned>(slot_index) < static_cast<unsigned>(context_->length())");
        if Context::IsElementTdzHole((*this).context_.internal_op_arrow_const_e867b().op_arrow(), slot_index) {
            return false;
        }
        Context::Set(
            DirectHandle::<Context>::internal_new_T_674_f08ef((*this).context_),
            slot_index,
            new_value,
            (*this).isolate_,
        );
        if lookup_result.maybe_assigned_flag == kNotAssigned {
            // Mutating a kNotAssigned context slot via the debugger invalidates
            // compiler assumptions that kNotAssigned slots are immutable.
            Isolate::MarkContextSlotNotAssignedIsUnreliable((*this).isolate_);
        }
        true
    }

    pub unsafe fn SetModuleVariableValue(
        this: *mut Self,
        variable_name: DirectHandle<String_>,
        new_value: DirectHandle<Object>,
    ) -> bool {
        let mut mode: VariableMode = 0;
        let mut init_flag: InitializationFlag = 0;
        let mut maybe_assigned_flag: MaybeAssignedFlag = 0;
        let cell_index = ScopeInfo::ModuleIndex(
            Context::scope_info((*this).context_.internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
            variable_name.internal_op_deref_const_6bcd5(),
            &raw mut mode,
            &raw mut init_flag,
            &raw mut maybe_assigned_flag,
            std::ptr::null_mut::<i32>(),
        );
        // Setting imports is currently not supported.
        if SourceTextModuleDescriptor::GetCellIndexKind(cell_index) != SourceTextModuleDescriptor::kExport {
            return false;
        }
        let module = DirectHandle::<SourceTextModule>::internal_new_T_Isolate_ptr_439a9(
            Context::module((*this).context_.internal_op_arrow_const_e867b().op_arrow()),
            (*this).isolate_,
        );
        let current_val = Cell::value(
            SourceTextModule::GetCell(module.op_arrow().internal_op_arrow_const_e867b().op_arrow(), cell_index)
                .op_arrow(),
        );
        if IsTheHole(current_val) || IsTdzHole(current_val) {
            return false;
        }
        SourceTextModule::StoreVariable(module, cell_index, new_value);
        true
    }

    pub unsafe fn SetScriptVariableValue(
        this: *mut Self,
        variable_name: DirectHandle<String_>,
        new_value: DirectHandle<Object>,
    ) -> bool {
        let script_contexts = DirectHandle::<ScriptContextTable>::internal_new_T_Isolate_ptr_439a9(
            Context::script_context_table(
                Context::native_context((*this).context_.internal_op_arrow_const_e867b().op_arrow()).op_arrow()
                    as *const Context,
            ),
            (*this).isolate_,
        );
        let mut lookup_result = rt::room!(VariableLookupResult);
        if ScriptContextTable::Lookup(
            script_contexts.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            variable_name,
            &raw mut lookup_result,
        ) {
            let script_context = DirectHandle::<Context>::internal_new_T_Isolate_ptr_439a9(
                ScriptContextTable::get(
                    script_contexts.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    lookup_result.context_index,
                ),
                (*this).isolate_,
            );
            let _cmp = CmpLTImpl_u32_u32(
                lookup_result.slot_index as u32,
                Context::length(script_context.op_arrow().internal_op_arrow_const_e867b().op_arrow()) as u32,
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"static_cast<unsigned>(lookup_result.slot_index) < static_cast<unsigned>(script_context->length())"
            );
            if Context::IsElementTdzHole(
                script_context.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                lookup_result.slot_index,
            ) {
                return false;
            }
            Context::Set(script_context, lookup_result.slot_index, new_value, (*this).isolate_);
            if lookup_result.maybe_assigned_flag == kNotAssigned {
                // Mutating a kNotAssigned context slot via the debugger invalidates
                // compiler assumptions that kNotAssigned slots are immutable.
                Isolate::MarkContextSlotNotAssignedIsUnreliable((*this).isolate_);
            }
            return true;
        }
        false
    }
}

/// Iterate over the actual scopes visible from a stack frame or from a closure.
/// The iteration proceeds from the innermost visible nested scope outwards.
/// All scopes are backed by an actual context except the local scope,
/// which is inserted "artificially" in the context chain.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopeIterator {
    pub isolate_: *mut Isolate,
    pub frame_inspector_: *mut FrameInspector,
    pub generator_: Handle<JSGeneratorObject>,
    /// The currently-executing function from the inspected frame, or null if this
    /// ScopeIterator has already iterated to any Scope outside that function.
    pub function_: Handle<JSFunction>,
    pub context_: Handle<Context>,
    /// The script and serialized scope tree containing the current scope. These
    /// start out as the paused script and move on to the caller's script when
    /// iteration leaves the root scope of a direct eval script.
    /// `current_scope_index_` indexes into `debug_scope_info_` and is set to -1
    /// once iteration leaves the outermost scope tree.
    /// `start_scope_index_` and `closure_scope_index_` always index into the
    /// paused script's scope tree.
    pub script_: Handle<Script>,
    pub debug_scope_info_: Handle<DebugScriptScopeInfo>,
    pub start_scope_index_: i32,
    pub closure_scope_index_: i32,
    pub current_scope_index_: i32,
    pub seen_script_scope_: bool,
    /// Set when paused at a return position. Iteration then starts at the
    /// closure scope and nested block, catch and with scopes are skipped.
    pub ignore_nested_scopes_: bool,
}

impl rt::Destroy for ScopeIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScopeIterator) { ScopeIterator::dtor(this) }
}

pub type ScopeIterator_ScopeType = u32;
impl ScopeIterator {
    pub const ScopeTypeGlobal: ScopeIterator_ScopeType = 0;
    pub const ScopeTypeLocal: ScopeIterator_ScopeType = 1;
    pub const ScopeTypeWith: ScopeIterator_ScopeType = 2;
    pub const ScopeTypeClosure: ScopeIterator_ScopeType = 3;
    pub const ScopeTypeCatch: ScopeIterator_ScopeType = 4;
    pub const ScopeTypeBlock: ScopeIterator_ScopeType = 5;
    pub const ScopeTypeScript: ScopeIterator_ScopeType = 6;
    pub const ScopeTypeEval: ScopeIterator_ScopeType = 7;
    pub const ScopeTypeModule: ScopeIterator_ScopeType = 8;

    pub const kScopeDetailsTypeIndex: i32 = 0;

    pub const kScopeDetailsObjectIndex: i32 = 1;

    pub const kScopeDetailsNameIndex: i32 = 2;

    pub const kScopeDetailsStartPositionIndex: i32 = 3;

    pub const kScopeDetailsEndPositionIndex: i32 = 4;

    pub const kScopeDetailsFunctionIndex: i32 = 5;

    pub const kScopeDetailsSize: i32 = 6;

    /// More scopes?
    #[inline]
    pub unsafe fn Done(this: *const Self) -> bool { (*this).context_.base.is_null() }
}

/// Indicates which variables should be visited. Either only variables from the
/// scope that are available on the stack, or all variables.
pub type ScopeIterator_Mode = i32;
pub mod scope_iterator_mode {
    pub const STACK: i32 = 0;
    pub const ALL: i32 = 1;
}

pub type ScopeIterator_VariableInfo = i32;
pub mod scope_iterator_variable_info {
    /// The scope does not declare any variables.
    pub const kEmpty: i32 = 0;
    /// The scope declares variables, but none of their values are available
    /// (i.e. all of them are optimized out or in their TDZ).
    pub const kAllUnavailable: i32 = 1;
    /// The scope declares at least one variable with an available value.
    pub const kAvailable: i32 = 2;
}

impl ScopeIterator {
    #[inline]
    pub unsafe fn GetScript(this: *const Self) -> DirectHandle<Script> {
        DirectHandle::<Script>::internal_new_T_674_f08ef((*this).script_)
    }

    /// Whether the current scope is backed by a scope in `debug_scope_info_`.
    #[inline]
    pub unsafe fn HasScope(this: *const Self) -> bool { (*this).current_scope_index_ != -1 }

    /// Whether the current scope is backed by `debug_scope_info_` and belongs to
    /// the paused function (i.e. its stack-allocated variables are available).
    #[inline]
    pub unsafe fn InInnerScope(this: *const Self) -> bool { !(*this).function_.base.is_null() && Self::HasScope(this) }

    #[inline]
    pub unsafe fn NeedsAndHasContext(this: *const Self) -> bool { Self::NeedsContext(this) && Self::HasContext(this) }

    #[inline]
    pub unsafe fn CurrentContext(this: *const Self) -> Handle<Context> { (*this).context_ }

    #[inline]
    pub unsafe fn CurrentDebugScope(this: *const Self) -> __Cr_optional_15d95<DebugScriptScope> {
        if (*this).current_scope_index_ == -1 {
            return __Cr_optional_15d95::<DebugScriptScope>::__Cr_new_nullopt_t_7c9c5(nullopt);
        }
        __Cr_optional_15d95::<DebugScriptScope>::__Cr_new_T_389_124fd(Self::current_scope(this))
    }

    /// Returns the innermost runtime context at the current position. Unlike
    /// CurrentContext(), this is also valid for scopes without their own context.
    #[inline]
    pub unsafe fn EvaluationContext(this: *const Self) -> Handle<Context> { (*this).context_ }

    #[inline]
    pub unsafe fn current_scope(this: *const Self) -> DebugScriptScope {
        DebugScriptScope::FromIndex(
            DirectHandle::<DebugScriptScopeInfo>::internal_new_T_674_f08ef((*this).debug_scope_info_),
            (*this).current_scope_index_,
        )
    }

    #[inline]
    pub unsafe fn closure_scope(this: *const Self) -> DebugScriptScope {
        DebugScriptScope::FromIndex(
            DirectHandle::<DebugScriptScopeInfo>::internal_new_T_674_f08ef((*this).debug_scope_info_),
            (*this).closure_scope_index_,
        )
    }

    #[inline]
    pub unsafe fn GetFrame(this: *const Self) -> *mut JavaScriptFrame {
        FrameInspector::javascript_frame((*this).frame_inspector_)
    }
}
