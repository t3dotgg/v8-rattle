// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/debug/debug-scopes.cc, src/debug/debug-scopes.h

use crate::include::v8_maybe::{Maybe, just_move};
use crate::lib::functional::function_16;
use crate::lib::optional::{NULLOPT, OptionalStorageBaseDebugScriptScope, optional};
use crate::lib::utility::pair;
use crate::opaque::{AllowAllocationTag, HeapObjectSizeTag};
use crate::src::ast::modules::{CellIndexKind, SourceTextModuleDescriptor};
use crate::src::base::logging::{check, check_ge, check_implies, check_lt, check_lt_2, unreachable, v8_fatal};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::builtins::accessors::Accessors;
use crate::src::common::globals::{
    ACQUIRE_LOAD, AllocationHint, AllocationType, InitializationFlag, MaybeAssignedFlag, NO_SOURCE_POSITION, ScopeType,
    ShouldThrow, VariableAllocationInfo, VariableLocation, VariableMode,
};
use crate::src::compiler::turboshaft::phase::Call;
use crate::src::copies::base::logging::cmp_lt_impl_lhs_u32_2;
use crate::src::debug::debug::BreakLocation;
use crate::src::debug::debug_frames::FrameInspector;
use crate::src::debug::debug_scope_info::{
    DebugScriptScope, DebugVariableInfo, ensure_debug_script_scope_info, find_closure_scope, find_eval_outer_scope,
    find_innermost_scope, is_debugger_visible_parent,
};
use crate::src::execution::frames::{
    CommonFrame, CommonFrameWithJSLinkage, CommonFrameWithJSLinkageVtable, JavaScriptFrame,
};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle, direct_handle_tagged, handle, indirect_handle_with_isolate};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::api_callbacks::AccessorInfo;
use crate::src::objects::casting::{cast, checked_cast_tagged};
use crate::src::objects::cell::Cell;
use crate::src::objects::contexts::{Context, ContextField, ScriptContextTable};
use crate::src::objects::debug_objects::{DebugInfo, DebugScriptScopeInfo};
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray, TaggedArrayBase};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::heap_object::{
    CastTraitsInternalizedString, HeapObject, is_context, is_js_object_heap_object, is_native_context_heap_object,
};
use crate::src::objects::hole::{OptimizedOut, TdzHole};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_generator::JSGeneratorObject;
use crate::src::objects::js_objects::{JSGlobalProxy, JSObject, JSReceiver};
use crate::src::objects::keys::{GetKeysConversion, KeyAccumulator, KeyCollectionMode};
use crate::src::objects::lookup::{LookupIterator, LookupIteratorConfiguration};
use crate::src::objects::name::Name;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball_predicates::{
    is_optimized_out_object, is_tdz_hole_object, is_the_hole_object, is_undefined, is_undefined_object,
};
use crate::src::objects::property_details::{ENUMERABLE_STRINGS, NONE};
use crate::src::objects::scope_info::{LocalNamesRange, LocalNamesRangeIterator, ScopeInfo, VariableLookupResult, ne};
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::source_text_module::SourceTextModule;
use crate::src::objects::string::{InternalizedString, String};
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedUnion};
use crate::src::objects::union::UnionHeapNumberBigInt;

/// Iterate over the actual scopes visible from a stack frame or from a closure.
/// The iteration proceeds from the innermost visible nested scope outwards.
/// All scopes are backed by an actual context except the local scope,
/// which is inserted "artificially" in the context chain.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopeIterator {
    pub isolate: *mut Isolate,
    pub frame_inspector: *mut FrameInspector,
    pub generator: Handle<JSGeneratorObject>,
    /// The currently-executing function from the inspected frame, or null if this
    /// ScopeIterator has already iterated to any Scope outside that function.
    pub function: Handle<JSFunction>,
    pub context: Handle<Context>,
    /// The script and serialized scope tree containing the current scope. These
    /// start out as the paused script and move on to the caller's script when
    /// iteration leaves the root scope of a direct eval script.
    /// `current_scope_index` indexes into `debug_scope_info` and is set to -1
    /// once iteration leaves the outermost scope tree.
    /// `start_scope_index` and `closure_scope_index` always index into the
    /// paused script's scope tree.
    pub script: Handle<Script>,
    pub debug_scope_info: Handle<DebugScriptScopeInfo>,
    pub start_scope_index: i32,
    pub closure_scope_index: i32,
    pub current_scope_index: i32,
    pub seen_script_scope: bool,
    /// Set when paused at a return position. Iteration then starts at the
    /// closure scope and nested block, catch and with scopes are skipped.
    pub ignore_nested_scopes: bool,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ScopeIteratorScopeType {
    ScopeTypeGlobal = 0,
    ScopeTypeLocal,
    ScopeTypeWith,
    ScopeTypeClosure,
    ScopeTypeCatch,
    ScopeTypeBlock,
    ScopeTypeScript,
    ScopeTypeEval,
    ScopeTypeModule,
}

/// Indicates which variables should be visited. Either only variables from the
/// scope that are available on the stack, or all variables.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ScopeIteratorMode {
    STACK,
    ALL,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ScopeIteratorVariableInfo {
    /// The scope does not declare any variables.
    Empty,
    /// The scope declares variables, but none of their values are available
    /// (i.e. all of them are optimized out or in their TDZ).
    AllUnavailable,
    /// The scope declares at least one variable with an available value.
    Available,
}

impl ScopeIteratorScopeType {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn scope_type(number: u32) -> Self {
        if !matches!(number, 0..=8) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl ScopeIterator {
    pub const SCOPE_DETAILS_TYPE_INDEX: i32 = 0;

    pub const SCOPE_DETAILS_OBJECT_INDEX: i32 = 1;

    pub const SCOPE_DETAILS_NAME_INDEX: i32 = 2;

    pub const SCOPE_DETAILS_START_POSITION_INDEX: i32 = 3;

    pub const SCOPE_DETAILS_END_POSITION_INDEX: i32 = 4;

    pub const SCOPE_DETAILS_FUNCTION_INDEX: i32 = 5;

    pub const SCOPE_DETAILS_SIZE: i32 = 6;

    /// More scopes?
    #[inline]
    pub unsafe fn done(this: *const Self) -> bool { (*this).context.base.is_null() }

    #[inline]
    pub unsafe fn get_script(this: *const Self) -> DirectHandle<Script> {
        DirectHandle::<Script>::from_handle((*this).script)
    }

    /// Whether the current scope is backed by a scope in `debug_scope_info`.
    #[inline]
    pub unsafe fn has_scope(this: *const Self) -> bool { (*this).current_scope_index != -1 }

    /// Whether the current scope is backed by `debug_scope_info` and belongs to
    /// the paused function (i.e. its stack-allocated variables are available).
    #[inline]
    pub unsafe fn in_inner_scope(this: *const Self) -> bool {
        !(*this).function.base.is_null() && Self::has_scope(this)
    }

    #[inline]
    pub unsafe fn needs_and_has_context(this: *const Self) -> bool {
        Self::needs_context(this) && Self::has_context(this)
    }

    #[inline]
    pub unsafe fn current_context(this: *const Self) -> Handle<Context> { (*this).context }

    #[inline]
    pub unsafe fn current_debug_scope(this: *const Self) -> optional<DebugScriptScope> {
        if (*this).current_scope_index == -1 {
            return optional::from_nullopt_t(NULLOPT);
        }
        optional::from_v(Self::current_scope(this))
    }

    /// Returns the innermost runtime context at the current position. Unlike
    /// current_context(), this is also valid for scopes without their own context.
    #[inline]
    pub unsafe fn evaluation_context(this: *const Self) -> Handle<Context> { (*this).context }

    #[inline]
    pub unsafe fn current_scope(this: *const Self) -> DebugScriptScope {
        DebugScriptScope::from_index(
            DirectHandle::<DebugScriptScopeInfo>::from_handle((*this).debug_scope_info),
            (*this).current_scope_index,
        )
    }

    #[inline]
    pub unsafe fn closure_scope(this: *const Self) -> DebugScriptScope {
        DebugScriptScope::from_index(
            DirectHandle::<DebugScriptScopeInfo>::from_handle((*this).debug_scope_info),
            (*this).closure_scope_index,
        )
    }

    #[inline]
    pub unsafe fn get_frame(this: *const Self) -> *mut JavaScriptFrame {
        FrameInspector::javascript_frame((*this).frame_inspector)
    }
}

impl rt::Destroy for ScopeIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScopeIterator) { ScopeIterator::destroy(this) }
}

impl ScopeIterator {
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, frame_inspector: *mut FrameInspector) {
        (*this).isolate = isolate;
        (*this).frame_inspector = frame_inspector;
        (*this).generator = Handle::<JSGeneratorObject>::new();
        (*this).function = FrameInspector::get_function((*this).frame_inspector);
        (*this).context = Handle::<Context>::new();
        (*this).script = FrameInspector::get_script((*this).frame_inspector);
        (*this).debug_scope_info = Handle::<DebugScriptScopeInfo>::new();
        (*this).start_scope_index = -1;
        (*this).closure_scope_index = -1;
        (*this).current_scope_index = -1;
        (*this).seen_script_scope = false;
        (*this).ignore_nested_scopes = false;
        if !is_context(FrameInspector::get_context(frame_inspector).deref_object()) {
            // Optimized frame, context or function cannot be materialized. Give up.
            return;
        }
        (*this).context =
            cast::<Handle<Object>, Handle<Context>, Context, Object>(FrameInspector::get_context(frame_inspector));
        // We should not instantiate a ScopeIterator for wasm frames.
        Self::try_parse_and_retrieve_scopes(this);
    }

    pub unsafe fn destroy(this: *mut Self) {}

    /// Similar to JSFunction::GetName return the function's name or it's inferred
    /// name.
    pub unsafe fn get_function_debug_name(this: *const Self) -> DirectHandle<Object> {
        if !(*this).function.base.is_null() {
            return DirectHandle::from_direct_handle(JSFunction::get_debug_name(
                (*this).isolate,
                DirectHandle::<JSFunction>::from_handle((*this).function),
                StrongAlias::<AllowAllocationTag, bool>::from_move(true),
            ));
        }
        if Self::has_scope(this) {
            // If the enclosing function has no context, `context->closure_context()`
            // belongs to some further outer function and can't be used for the name.
            let mut scope = optional::<DebugScriptScope>::from_v(Self::current_scope(this));
            while OptionalStorageBaseDebugScriptScope::has_value_3(&raw const scope.base.base.base.base.base)
                && !DebugScriptScope::is_function_scope(optional::<DebugScriptScope>::arrow_mut(&raw mut scope))
            {
                scope = DebugScriptScope::parent(optional::<DebugScriptScope>::arrow_mut(&raw mut scope));
            }
            if !OptionalStorageBaseDebugScriptScope::has_value_3(&raw const scope.base.base.base.base.base)
                || !DebugScriptScope::needs_context(optional::<DebugScriptScope>::arrow_mut(&raw mut scope))
            {
                return DirectHandle::from_handle_undefined(FactoryBase::<Factory>::undefined_value(Isolate::factory(
                    (*this).isolate,
                )
                    as *mut FactoryBase<Factory>));
            }
        }
        if !is_native_context_heap_object((*this).context.deref().base) {
            let closure_info = Context::scope_info(Context::closure_context((*this).context.arrow().arrow()).arrow());
            let debug_name = DirectHandle::<String>::with_object(
                ScopeInfo::function_debug_name(closure_info.arrow()),
                (*this).isolate,
            );
            if String::length(debug_name.arrow().arrow().arrow()) > 0 {
                return DirectHandle::from_direct_handle(debug_name);
            }
        }
        DirectHandle::from_handle_undefined(FactoryBase::<Factory>::undefined_value(
            Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>
        ))
    }

    pub unsafe fn construct_with_function(this: *mut Self, isolate: *mut Isolate, function: DirectHandle<JSFunction>) {
        (*this).isolate = isolate;
        (*this).frame_inspector = std::ptr::null_mut::<FrameInspector>();
        (*this).generator = Handle::<JSGeneratorObject>::new();
        (*this).function = Handle::<JSFunction>::new();
        (*this).context =
            Handle::<Context>::with_object(JSFunction::context(function.arrow().arrow().arrow()), isolate);
        (*this).script = Handle::<Script>::new();
        (*this).debug_scope_info = Handle::<DebugScriptScopeInfo>::new();
        (*this).start_scope_index = -1;
        (*this).closure_scope_index = -1;
        (*this).current_scope_index = -1;
        (*this).seen_script_scope = false;
        (*this).ignore_nested_scopes = false;
        if !SharedFunctionInfo::is_subject_to_debugging(JSFunction::shared(function.arrow().arrow().arrow()).arrow()) {
            (*this).context = Handle::<Context>::new();
            return;
        }
        (*this).script = handle::<Tagged<Script>, Script>(
            cast::<TaggedHeapObject, Tagged<Script>, Script, HeapObject>(SharedFunctionInfo::script(
                JSFunction::shared(function.arrow().arrow().arrow()).arrow(),
            )),
            isolate,
        );
        Self::unwrap_evaluation_context(this);
    }

    pub unsafe fn construct_with_generator(
        this: *mut Self,
        isolate: *mut Isolate,
        generator: Handle<JSGeneratorObject>,
    ) {
        (*this).isolate = isolate;
        (*this).frame_inspector = std::ptr::null_mut::<FrameInspector>();
        (*this).generator = generator;
        (*this).function =
            Handle::<JSFunction>::with_object(JSGeneratorObject::function(generator.arrow().arrow()), isolate);
        (*this).context =
            Handle::<Context>::with_object(JSGeneratorObject::context(generator.arrow().arrow()), isolate);
        (*this).script = Handle::<Script>::with_object(
            cast::<TaggedHeapObject, Tagged<Script>, Script, HeapObject>(SharedFunctionInfo::script(
                JSFunction::shared((*this).function.arrow().arrow()).arrow(),
            )),
            isolate,
        );
        (*this).debug_scope_info = Handle::<DebugScriptScopeInfo>::new();
        (*this).start_scope_index = -1;
        (*this).closure_scope_index = -1;
        (*this).current_scope_index = -1;
        (*this).seen_script_scope = false;
        (*this).ignore_nested_scopes = false;
        check!(
            SharedFunctionInfo::is_subject_to_debugging(JSFunction::shared((*this).function.arrow().arrow()).arrow()),
            c"function_->shared()->IsSubjectToDebugging()"
        );
        Self::try_parse_and_retrieve_scopes(this);
    }

    /// Restart to the first scope and context.
    pub unsafe fn restart(this: *mut Self) {
        (*this).function = FrameInspector::get_function((*this).frame_inspector);
        (*this).context = cast::<Handle<Object>, Handle<Context>, Context, Object>(FrameInspector::get_context(
            (*this).frame_inspector,
        ));
        // Iteration may have moved on to the caller's script of a direct eval.
        (*this).script = FrameInspector::get_script((*this).frame_inspector);
        (*this).debug_scope_info =
            ensure_debug_script_scope_info((*this).isolate, DirectHandle::<Script>::from_handle((*this).script));
        (*this).current_scope_index = (*this).start_scope_index;
        if (*this).ignore_nested_scopes {
            Self::unwind_to_closure_context(this);
        }
        Self::unwrap_evaluation_context(this);
        (*this).seen_script_scope = false;
    }

    pub unsafe fn try_parse_and_retrieve_scopes(this: *mut Self) {
        // Catch the case when the debugger stops in an internal function.
        let shared_info = DirectHandle::<SharedFunctionInfo>::with_object(
            JSFunction::shared((*this).function.arrow().arrow()),
            (*this).isolate,
        );
        if is_undefined(SharedFunctionInfo::script(shared_info.arrow().arrow().arrow())) {
            (*this).start_scope_index = -1;
            (*this).closure_scope_index = -1;
            (*this).current_scope_index = (*this).closure_scope_index;
            (*this).context = handle::<Tagged<Context>, Context>(
                JSFunction::context((*this).function.arrow().arrow()),
                (*this).isolate,
            );
            (*this).function = Handle::<JSFunction>::new();
            return;
        }
        let mut ignore_nested_scopes = false;
        if SharedFunctionInfo::has_break_info(shared_info.arrow().arrow().arrow(), (*this).isolate)
            && !(*this).frame_inspector.is_null()
        {
            // The source position at return is always the end of the function,
            // which is not consistent with the current scope chain. Therefore all
            // nested with, catch and block contexts are skipped, and we can only
            // inspect the function scope.
            // This can only happen if we set a break point inside right before the
            // return, which requires a debug info to be available.
            let debug_info = Handle::<DebugInfo>::with_object(
                SharedFunctionInfo::get_debug_info(shared_info.arrow().arrow().arrow(), (*this).isolate),
                (*this).isolate,
            );
            // Find the break point where execution has stopped.
            let location = BreakLocation::from_frame(debug_info, Self::get_frame(this));
            ignore_nested_scopes = BreakLocation::is_return(&raw const location);
        }
        let script = DirectHandle::<Script>::with_object(
            cast::<TaggedHeapObject, Tagged<Script>, Script, HeapObject>(SharedFunctionInfo::script(
                shared_info.arrow().arrow().arrow(),
            )),
            (*this).isolate,
        );
        (*this).debug_scope_info = ensure_debug_script_scope_info((*this).isolate, script);
        if (*this).debug_scope_info.base.is_null() {
            // A failed reparse indicates that the preparser has diverged from the
            // parser, that the preparse data given to the initial parse was faulty, or
            // a stack overflow.
            // Silently fail by presenting an empty context chain.
            (*this).context = Handle::<Context>::new();
            return;
        }
        let mut debug_closure_scope = find_closure_scope(
            DirectHandle::<DebugScriptScopeInfo>::from_handle((*this).debug_scope_info),
            shared_info.deref(),
        );
        if !OptionalStorageBaseDebugScriptScope::has_value_3(&raw const debug_closure_scope.base.base.base.base.base) {
            (*this).context = Handle::<Context>::new();
            return;
        }
        (*this).closure_scope_index =
            (*optional::<DebugScriptScope>::arrow_mut(&raw mut debug_closure_scope)).scope_index();
        (*this).start_scope_index = find_innermost_scope(
            *optional::<DebugScriptScope>::deref_mut_2(&raw mut debug_closure_scope),
            Self::get_source_position(this),
        )
        .scope_index();
        (*this).current_scope_index = (*this).start_scope_index;
        if ignore_nested_scopes {
            (*this).ignore_nested_scopes = true;
            (*this).current_scope_index = (*this).closure_scope_index;
            (*this).start_scope_index = (*this).current_scope_index;
            Self::unwind_to_closure_context(this);
        }
        Self::unwrap_evaluation_context(this);
    }

    pub unsafe fn unwind_to_closure_context(this: *mut Self) {
        // ignore_nested_scopes is only used for the return-position breakpoint,
        // so we can safely assume that the closure context for the current
        // function exists if it needs one. The `Return` bytecode does not pop
        // block, catch or with contexts, so the frame's context may still be one
        // of those. If the closure scope doesn't need a context, the scopes outside
        // of it start with the function's context.
        if DebugScriptScope::needs_context(&Self::closure_scope(this)) {
            (*this).context = handle::<Tagged<Context>, Context>(
                Context::closure_context((*this).context.arrow().arrow()),
                (*this).isolate,
            );
        } else {
            (*this).context = handle::<Tagged<Context>, Context>(
                JSFunction::context((*this).function.arrow().arrow()),
                (*this).isolate,
            );
        }
    }

    pub unsafe fn unwrap_evaluation_context_with_context(context: Tagged<Context>) -> Tagged<Context> {
        if !Context::is_debug_evaluate_context(context.arrow()) {
            return context;
        }
        let mut current = context;
        loop {
            let wrapped = Context::get_no_cell(current.arrow(), ContextField::WRAPPED_CONTEXT_INDEX as i32);
            if is_context(wrapped) {
                current = cast::<TaggedObject, Tagged<Context>, Context, Object>(wrapped);
            } else {
                current = Context::previous(current.arrow());
            }
            if !Context::is_debug_evaluate_context(current.arrow()) {
                break;
            }
        }
        current
    }

    pub unsafe fn unwrap_evaluation_context(this: *mut Self) {
        (*this).context = handle::<Tagged<Context>, Context>(
            Self::unwrap_evaluation_context_with_context((*this).context.deref()),
            (*this).isolate,
        );
    }

    pub unsafe fn materialize_scope_details(this: *mut Self) -> DirectHandle<JSObject> {
        // Calculate the size of the result.
        let details = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
            Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
            Self::SCOPE_DETAILS_SIZE as u32,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        // Fill in scope details.
        <TaggedArrayBase<FixedArray, Object>>::set(
            details.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            Self::SCOPE_DETAILS_TYPE_INDEX as u32,
            Smi::from_int(Self::type_(this) as i32),
        );
        let scope_object = DirectHandle::<JSObject>::from_handle(Self::scope_object(this, ScopeIteratorMode::ALL));
        <TaggedArrayBase<FixedArray, Object>>::set_value(
            details.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            Self::SCOPE_DETAILS_OBJECT_INDEX as u32,
            TaggedObject::from_tagged_impl(scope_object.deref().base.base),
            DEFAULT_MODE,
        );
        if matches!(Self::type_(this), ScopeIteratorScopeType::ScopeTypeGlobal)
            || matches!(Self::type_(this), ScopeIteratorScopeType::ScopeTypeScript)
        {
            return DirectHandle::from_handle_js_array(Factory::new_js_array_with_elements(
                Isolate::factory((*this).isolate),
                DirectHandle::<FixedArrayBase>::from_direct_handle_fixed_array(details),
                ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
                AllocationType::Young,
            ));
        } else if Self::has_context(this) {
            let closure_name = Self::get_function_debug_name(this);
            <TaggedArrayBase<FixedArray, Object>>::set_value(
                details.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                Self::SCOPE_DETAILS_NAME_INDEX as u32,
                closure_name.deref_object(),
                DEFAULT_MODE,
            );
            <TaggedArrayBase<FixedArray, Object>>::set(
                details.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                Self::SCOPE_DETAILS_START_POSITION_INDEX as u32,
                Smi::from_int(Self::start_position(this)),
            );
            <TaggedArrayBase<FixedArray, Object>>::set(
                details.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                Self::SCOPE_DETAILS_END_POSITION_INDEX as u32,
                Smi::from_int(Self::end_position(this)),
            );
            if Self::in_inner_scope(this) {
                <TaggedArrayBase<FixedArray, Object>>::set_value(
                    details.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                    Self::SCOPE_DETAILS_FUNCTION_INDEX as u32,
                    TaggedObject::from_tagged_impl((*this).function.deref().base.base),
                    DEFAULT_MODE,
                );
            }
        }
        DirectHandle::from_handle_js_array(Factory::new_js_array_with_elements(
            Isolate::factory((*this).isolate),
            DirectHandle::<FixedArrayBase>::from_direct_handle_fixed_array(details),
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            AllocationType::Young,
        ))
    }

    pub unsafe fn has_position_info(this: *mut Self) -> bool {
        Self::has_scope(this) || !is_native_context_heap_object((*this).context.deref().base)
    }

    pub unsafe fn start_position(this: *mut Self) -> i32 {
        if Self::has_scope(this) {
            return DebugScriptScope::start_position(&Self::current_scope(this));
        }
        if is_native_context_heap_object((*this).context.deref().base) {
            return 0;
        }
        ScopeInfo::start_position(
            Context::scope_info(Context::closure_context((*this).context.arrow().arrow()).arrow()).arrow(),
        )
    }

    pub unsafe fn end_position(this: *mut Self) -> i32 {
        if Self::has_scope(this) {
            return DebugScriptScope::end_position(&Self::current_scope(this));
        }
        if is_native_context_heap_object((*this).context.deref().base) {
            return 0;
        }
        ScopeInfo::end_position(
            Context::scope_info(Context::closure_context((*this).context.arrow().arrow()).arrow()).arrow(),
        )
    }

    /// Returns whether the current scope declares any variables.
    pub unsafe fn declares_locals(this: *const Self, mode: ScopeIteratorMode) -> bool {
        let type_ = Self::type_(this);
        if matches!(type_, ScopeIteratorScopeType::ScopeTypeWith) {
            return matches!(mode, ScopeIteratorMode::ALL);
        }
        if matches!(type_, ScopeIteratorScopeType::ScopeTypeGlobal) {
            return matches!(mode, ScopeIteratorMode::ALL);
        }
        let mut declares_local = false;
        let visitor = DeclaresLocalsClosure { declares_local: &raw mut declares_local };
        {
            rt::temp!(t, function_16);
            function_16::construct::<DeclaresLocalsClosure>(t.p(), visitor);
            Self::visit_scope(this, t.live(), mode);
        }
        declares_local
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclaresLocalsClosure {
    pub declares_local: *mut bool,
}

impl DeclaresLocalsClosure {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        name: DirectHandle<String>,
        value: DirectHandle<Object>,
        scope_type: ScopeIteratorScopeType,
    ) -> bool {
        *(*this).declares_local = true;
        true
    }
}

impl Call<DirectHandle<String>, DirectHandle<Object>, ScopeIteratorScopeType, bool> for DeclaresLocalsClosure {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        name: DirectHandle<String>,
        value: DirectHandle<Object>,
        scope_type: ScopeIteratorScopeType,
    ) -> bool {
        DeclaresLocalsClosure::call(this, name, value, scope_type)
    }
}

impl ScopeIterator {
    /// Classifies the variables declared by the current scope.
    pub unsafe fn get_variable_info(this: *const Self, mode: ScopeIteratorMode) -> ScopeIteratorVariableInfo {
        let type_ = Self::type_(this);
        // `with` and global scopes are backed by arbitrary objects. Consistent with
        // declares_locals(), we treat them as having available variables.
        if matches!(type_, ScopeIteratorScopeType::ScopeTypeWith | ScopeIteratorScopeType::ScopeTypeGlobal) {
            return if matches!(mode, ScopeIteratorMode::ALL) {
                ScopeIteratorVariableInfo::Available
            } else {
                ScopeIteratorVariableInfo::Empty
            };
        }
        let mut result = ScopeIteratorVariableInfo::Empty;
        let visitor = GetVariableInfoClosure { result: &raw mut result };
        {
            rt::temp!(t, function_16);
            function_16::construct::<GetVariableInfoClosure>(t.p(), visitor);
            Self::visit_scope(this, t.live(), mode);
        }
        result
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetVariableInfoClosure {
    pub result: *mut ScopeIteratorVariableInfo,
}

impl GetVariableInfoClosure {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        name: DirectHandle<String>,
        value: DirectHandle<Object>,
        scope_type: ScopeIteratorScopeType,
    ) -> bool {
        // Keep in sync with scope_object(), which installs the "value unavailable"
        // accessor for these values.
        if is_optimized_out_object(value.deref_object()) || is_tdz_hole_object(value.deref_object()) {
            *(*this).result = ScopeIteratorVariableInfo::AllUnavailable;
            return false;
        }
        *(*this).result = ScopeIteratorVariableInfo::Available;
        true
    }
}

impl Call<DirectHandle<String>, DirectHandle<Object>, ScopeIteratorScopeType, bool> for GetVariableInfoClosure {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        name: DirectHandle<String>,
        value: DirectHandle<Object>,
        scope_type: ScopeIteratorScopeType,
    ) -> bool {
        GetVariableInfoClosure::call(this, name, value, scope_type)
    }
}

impl ScopeIterator {
    /// Returns whether the current scope should be ignored by debugger scope
    /// numbers.
    pub unsafe fn should_ignore(this: *const Self) -> bool {
        // Empty scopes are reported (e.g. so that they can be matched against
        // source maps), except for an empty script scope or eval scope. The latter
        // is also the root scope of wrapped functions and Function() functions.
        (matches!(Self::type_(this), ScopeIteratorScopeType::ScopeTypeScript)
            || (Self::has_scope(this)
                && matches!(DebugScriptScope::scope_type(&Self::current_scope(this)), ScopeType::EVAL_SCOPE)))
            && !Self::declares_locals(this, ScopeIteratorMode::ALL)
    }

    /// Advances the iterator by the given scope number, skipping ignored scopes.
    /// Returns true if the scope was found, false otherwise.
    pub unsafe fn advance_to_scope_number(this: *mut Self, mut scope_number: i32) -> bool {
        while !Self::done(this) && Self::should_ignore(this) {
            Self::next(this);
        }
        while !Self::done(this) && scope_number > 0 {
            scope_number -= 1;
            Self::next(this);
            while !Self::done(this) && Self::should_ignore(this) {
                Self::next(this);
            }
        }
        scope_number == 0 && !Self::done(this)
    }

    pub unsafe fn in_paused_function_scopes(this: *const Self) -> bool {
        if (*this).function.base.is_null() || !Self::has_scope(this) {
            return false;
        }
        // `function` is only reset after Next() has moved past the closure scope,
        // so explicitly check that the closure scope is (an ancestor of) the current
        // scope.
        let mut scope = optional::<DebugScriptScope>::from_v(Self::current_scope(this));
        while OptionalStorageBaseDebugScriptScope::has_value_3(&raw const scope.base.base.base.base.base) {
            if (*optional::<DebugScriptScope>::arrow_mut(&raw mut scope)).scope_index() == (*this).closure_scope_index {
                return true;
            }
            scope = DebugScriptScope::parent(optional::<DebugScriptScope>::arrow_mut(&raw mut scope));
        }
        false
    }

    /// Whether `context` belongs to the current script (`script`).
    ///
    /// ScopeIterator walks the static DebugScriptScope tree (`current_scope()` in
    /// `script`) in lockstep with the runtime Context chain (`context`), and
    /// has_context() matches a context-requiring static scope to `context` by
    /// comparing unique_id_in_script().
    ///
    /// unique_id_in_script() is only unique within a single script (character start
    /// offset for ordinary scopes, or -2 for both EVAL_SCOPE and MODULE_SCOPE).
    /// When execution pauses before an inner scope's runtime context has been
    /// pushed (or after all contexts created inside an eval / new Function script
    /// have been unwound while `current_scope()` has not yet crossed
    /// find_eval_outer_scope()), `context` already points to an enclosing runtime
    /// context created outside the paused function or by an outer/caller script.
    ///
    /// Returns true iff `context` was allocated for a scope in `script` (and,
    /// while still inside in_paused_function_scopes(), inside the paused function
    /// itself rather than its outer creation context `function->context()`,
    /// except for top-level script/module code which executes directly in its own
    /// ScriptContext/ModuleContext), making unique_id_in_script() comparison with
    /// `current_scope()` meaningful.
    pub unsafe fn context_belongs_to_current_script(this: *const Self) -> bool {
        if !Self::has_scope(this) {
            return true;
        }
        let closure_created_in_own_context = DebugScriptScope::is_script_scope(&Self::current_scope(this))
            || DebugScriptScope::is_module_scope(&Self::current_scope(this));
        // 1. While we are still inside the scopes of the paused function,
        // *context == unwrap_evaluation_context(function->context()) indicates that
        // none of the paused function's own contexts have been pushed yet (e.g.
        // pausing in a function before context allocation). Top-level script and
        // module functions are the exception because they execute directly within
        // their own ScriptContext / ModuleContext.
        if Self::in_paused_function_scopes(this) {
            if !closure_created_in_own_context
                && (*this).context.deref().base.base.eq(Self::unwrap_evaluation_context_with_context(
                    JSFunction::context((*this).function.arrow().arrow()),
                )
                .base
                .base)
            {
                return false;
            }
            return true;
        }
        // 2. If the current script is a direct eval script, walk the caller's
        // ScopeInfo chain. If context matches the eval call site's ScopeInfo or any
        // enclosing caller scope, the runtime context chain has already unwound into
        // the caller script, so context does not belong to script.
        if Script::has_eval_from_scope_info((*this).script.arrow().arrow()) {
            let mut eval_caller = cast::<TaggedObject, Tagged<ScopeInfo>, ScopeInfo, Object>(
                Script::eval_from_scope_info((*this).script.arrow().arrow()),
            );
            loop {
                if Context::scope_info((*this).context.arrow().arrow()).base.base.eq(eval_caller.base.base) {
                    return false;
                }
                if !ScopeInfo::has_outer_scope_info(eval_caller.arrow()) {
                    break;
                }
                eval_caller = ScopeInfo::outer_scope_info_2(eval_caller.arrow());
            }
        }
        // 3. For any other inner scope not in the paused function, reaching a
        // NativeContext, ScriptContext, or ModuleContext means all runtime contexts
        // allocated by the current script have been unwound, unless current_scope()
        // is itself the top-level script or module scope.
        if !closure_created_in_own_context
            && (is_native_context_heap_object((*this).context.deref().base)
                || Context::is_script_context((*this).context.arrow().arrow())
                || Context::is_module_context((*this).context.arrow().arrow()))
        {
            return false;
        }
        true
    }

    pub unsafe fn has_context(this: *const Self) -> bool {
        if Self::has_scope(this) && Self::needs_context(this) {
            // In rare cases we pause in a scope that doesn't have its context pushed
            // yet. E.g. when pausing in for-of loop headers (see
            // https://crbug.com/399002824).
            if !Self::context_belongs_to_current_script(this) {
                return false;
            }
            // Otherwise, context belongs to the same script as current_scope() and
            // we can detect a not-yet-pushed context by comparing the scope ID of the
            // parsed scope and the runtime scope.
            if DebugScriptScope::unique_id_in_script(&Self::current_scope(this))
                != ScopeInfo::unique_id_in_script(Context::scope_info((*this).context.arrow().arrow()).arrow())
            {
                return false;
            }
        }
        !Self::has_scope(this) || Self::needs_context(this)
    }

    pub unsafe fn needs_context(this: *const Self) -> bool {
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
        check_implies!(needs_context && (*this).current_scope_index == (*this).closure_scope_index && (DebugScriptScope::is_function_scope(&Self::current_scope(this)) || DebugScriptScope::is_eval_scope(&Self::current_scope(this))) && !(*this).function.base.is_null(), Self::unwrap_evaluation_context_with_context(JSFunction::context((*this).function.arrow().arrow())).base.base.ne((*this).context.deref().base.base), c"needs_context && current_scope_index_ == closure_scope_index_ && (current_scope().is_function_scope() || current_scope().is_eval_scope()) && !function_.is_null() implies UnwrapEvaluationContext(function_->context()) != *context_");
        needs_context
    }

    pub unsafe fn advance_one_context(this: *mut Self) {
        (*this).context =
            handle::<Tagged<Context>, Context>(Context::previous((*this).context.arrow().arrow()), (*this).isolate);
    }

    pub unsafe fn advance_scope(this: *mut Self) {
        if Self::needs_and_has_context(this) {
            // current_scope() needs a context so moving one scope up requires us to
            // also move up one context.
            Self::advance_one_context(this);
        }
        let origin = Self::current_scope(this);
        let mut parent = DebugScriptScope::parent(&raw const origin);
        while OptionalStorageBaseDebugScriptScope::has_value_3(&raw const parent.base.base.base.base.base) {
            (*this).current_scope_index = (*optional::<DebugScriptScope>::arrow_mut(&raw mut parent)).scope_index();
            if is_debugger_visible_parent(&raw const origin, optional::<DebugScriptScope>::deref_mut_2(&raw mut parent))
            {
                return;
            }
            if Self::needs_and_has_context(this) {
                Self::advance_one_context(this);
            }
            parent = DebugScriptScope::parent(optional::<DebugScriptScope>::arrow_mut(&raw mut parent));
        }
        let mut outer = find_eval_outer_scope((*this).isolate, DirectHandle::<Script>::from_handle((*this).script));
        if optional::<DebugScriptScope>::to_bool_2(&raw const outer) {
            // The root scope of the paused script is either the closure scope itself
            // or one of its ancestors, so we have left the paused function by now.
            // Reset `function` right away: `closure_scope_index` indexes into the
            // paused script's scope tree, so comparing it with `current_scope_index`
            // in the caller's script tree is meaningless (e.g. both are 0 when
            // pausing in the top-level code of a direct eval called from another
            // eval's top-level code).
            // Do not skip `outer` if `outer->is_hidden()` is true: like
            // `try_parse_and_retrieve_scopes()`, `find_eval_outer_scope()` lands on the
            // innermost scope at the eval call site (such as the outer block scope
            // of a `for (let ...)` loop when eval is called in the initializer).
            (*this).function = Handle::<JSFunction>::new();
            (*this).script = handle::<Tagged<Script>, Script>(
                cast::<TaggedHeapObject, Tagged<Script>, Script, HeapObject>(SharedFunctionInfo::script(
                    Script::eval_from_shared((*this).script.arrow().arrow()).arrow(),
                )),
                (*this).isolate,
            );
            (*this).debug_scope_info = handle::<Tagged<DebugScriptScopeInfo>, DebugScriptScopeInfo>(
                (*optional::<DebugScriptScope>::arrow_mut(&raw mut outer)).info().deref(),
                (*this).isolate,
            );
            (*this).current_scope_index = (*optional::<DebugScriptScope>::arrow_mut(&raw mut outer)).scope_index();
        } else {
            // We left the root of the outermost scope tree we can reach (e.g. the
            // root of an indirect eval, a `new Function` or a wrapped function).
            // Continue with the runtime context chain.
            (*this).current_scope_index = -1;
        }
    }

    pub unsafe fn advance_context(this: *mut Self) { Self::advance_one_context(this); }

    /// Move to the next scope.
    pub unsafe fn next(this: *mut Self) {
        let scope_type = Self::type_(this);
        if matches!(scope_type, ScopeIteratorScopeType::ScopeTypeGlobal) {
            // The global scope is always the last in the chain.
            (*this).context = Handle::<Context>::new();
            return;
        }
        let leaving_closure = (*this).current_scope_index == (*this).closure_scope_index;
        if matches!(scope_type, ScopeIteratorScopeType::ScopeTypeScript) {
            (*this).seen_script_scope = true;
            if Context::is_script_context((*this).context.arrow().arrow()) {
                (*this).context = handle::<Tagged<Context>, Context>(
                    Context::previous((*this).context.arrow().arrow()),
                    (*this).isolate,
                );
            }
            (*this).current_scope_index = -1;
        } else if Self::has_scope(this) {
            Self::advance_scope(this);
        } else {
            Self::advance_context(this);
        }
        Self::unwrap_evaluation_context(this);
        if leaving_closure {
            (*this).function = Handle::<JSFunction>::new();
        }
    }

    /// Return the type of the current scope.
    pub unsafe fn type_(this: *const Self) -> ScopeIteratorScopeType {
        if Self::has_scope(this) {
            match DebugScriptScope::scope_type(&Self::current_scope(this)) {
                ScopeType::FUNCTION_SCOPE => {
                    return if Self::in_inner_scope(this) {
                        ScopeIteratorScopeType::ScopeTypeLocal
                    } else {
                        ScopeIteratorScopeType::ScopeTypeClosure
                    };
                }
                ScopeType::MODULE_SCOPE => return ScopeIteratorScopeType::ScopeTypeModule,
                ScopeType::SCRIPT_SCOPE | ScopeType::REPL_MODE_SCOPE => return ScopeIteratorScopeType::ScopeTypeScript,
                ScopeType::WITH_SCOPE => return ScopeIteratorScopeType::ScopeTypeWith,
                ScopeType::CATCH_SCOPE => return ScopeIteratorScopeType::ScopeTypeCatch,
                ScopeType::BLOCK_SCOPE | ScopeType::CLASS_SCOPE => return ScopeIteratorScopeType::ScopeTypeBlock,
                ScopeType::EVAL_SCOPE => {
                    return if Self::in_inner_scope(this) {
                        ScopeIteratorScopeType::ScopeTypeEval
                    } else {
                        ScopeIteratorScopeType::ScopeTypeClosure
                    };
                }
                ScopeType::SHADOW_REALM_SCOPE => {
                    // TODO(v8:11989): New ScopeType for ShadowRealms?
                    return ScopeIteratorScopeType::ScopeTypeScript;
                }
            }
        }
        if is_native_context_heap_object((*this).context.deref().base) {
            // If we are at the native context and have not yet seen script scope,
            // fake it.
            return if (*this).seen_script_scope {
                ScopeIteratorScopeType::ScopeTypeGlobal
            } else {
                ScopeIteratorScopeType::ScopeTypeScript
            };
        }
        if Context::is_function_context((*this).context.arrow().arrow())
            || Context::is_eval_context((*this).context.arrow().arrow())
            || Context::is_debug_evaluate_context((*this).context.arrow().arrow())
        {
            return ScopeIteratorScopeType::ScopeTypeClosure;
        }
        if Context::is_catch_context((*this).context.arrow().arrow()) {
            return ScopeIteratorScopeType::ScopeTypeCatch;
        }
        if Context::is_block_context((*this).context.arrow().arrow()) {
            return ScopeIteratorScopeType::ScopeTypeBlock;
        }
        if Context::is_module_context((*this).context.arrow().arrow()) {
            return ScopeIteratorScopeType::ScopeTypeModule;
        }
        if Context::is_script_context((*this).context.arrow().arrow()) {
            return ScopeIteratorScopeType::ScopeTypeScript;
        }
        ScopeIteratorScopeType::ScopeTypeWith
    }

    /// Return the JavaScript object with the content of the current scope.
    pub unsafe fn scope_object(this: *mut Self, mode: ScopeIteratorMode) -> Handle<JSObject> {
        let type_ = Self::type_(this);
        if matches!(type_, ScopeIteratorScopeType::ScopeTypeGlobal) {
            return Handle::from_handle::<JSGlobalProxy>(handle::<Tagged<JSGlobalProxy>, JSGlobalProxy>(
                Context::global_proxy((*this).context.arrow().arrow()),
                (*this).isolate,
            ));
        }
        if matches!(type_, ScopeIteratorScopeType::ScopeTypeWith) {
            return Self::with_context_extension(this);
        }
        let scope = Factory::new_slow_js_object_with_null_proto(Isolate::factory((*this).isolate));
        let visitor = ScopeObjectClosure { this_: this, scope };
        {
            rt::temp!(t, function_16);
            function_16::construct::<ScopeObjectClosure>(t.p(), visitor);
            Self::visit_scope(this, t.live(), mode);
        }
        scope
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopeObjectClosure {
    pub this_: *mut ScopeIterator,
    pub scope: Handle<JSObject>,
}

impl ScopeObjectClosure {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        name: DirectHandle<String>,
        value: DirectHandle<Object>,
        scope_type: ScopeIteratorScopeType,
    ) -> bool {
        if is_optimized_out_object(value.deref_object()) {
            JSObject::set_accessor(
                DirectHandle::<JSObject>::from_handle((*this).scope),
                DirectHandle::<Name>::from_direct_handle(name),
                DirectHandle::<AccessorInfo>::from_handle(Factory::value_unavailable_accessor(Isolate::factory(
                    (*(*this).this_).isolate,
                ))),
                NONE,
            )
            .check();
        } else if is_tdz_hole_object(value.deref_object()) {
            let is_overriden_repl_let = matches!(scope_type, ScopeIteratorScopeType::ScopeTypeScript)
                && JSReceiver::has_own_property_name(
                    (*(*this).this_).isolate,
                    DirectHandle::<JSReceiver>::from_handle_js_object((*this).scope),
                    DirectHandle::<Name>::from_direct_handle(name),
                )
                .from_maybe(&true);
            if !is_overriden_repl_let {
                // We also use the hole to represent overridden let-declarations via
                // REPL mode in a script context. Don't install the unavailable accessor
                // in that case.
                JSObject::set_accessor(
                    DirectHandle::<JSObject>::from_handle((*this).scope),
                    DirectHandle::<Name>::from_direct_handle(name),
                    DirectHandle::<AccessorInfo>::from_handle(Factory::value_unavailable_accessor(Isolate::factory(
                        (*(*this).this_).isolate,
                    ))),
                    NONE,
                )
                .check();
            }
        } else {
            // Overwrite properties. Sometimes names in the same scope can collide,
            // e.g. with extension objects introduced via local eval.
            JSReceiver::create_data_property(
                (*(*this).this_).isolate,
                DirectHandle::<JSReceiver>::from_handle_js_object((*this).scope),
                DirectHandle::<Name>::from_direct_handle(name),
                value,
                just_move::<ShouldThrow>(ShouldThrow::DontThrow),
            )
            .check();
        }
        false
    }
}

impl Call<DirectHandle<String>, DirectHandle<Object>, ScopeIteratorScopeType, bool> for ScopeObjectClosure {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        name: DirectHandle<String>,
        value: DirectHandle<Object>,
        scope_type: ScopeIteratorScopeType,
    ) -> bool {
        ScopeObjectClosure::call(this, name, value, scope_type)
    }
}

impl ScopeIterator {
    /// Helper functions.
    pub unsafe fn visit_scope(this: *const Self, visitor: *const function_16, mode: ScopeIteratorMode) {
        match Self::type_(this) {
            ScopeIteratorScopeType::ScopeTypeLocal
            | ScopeIteratorScopeType::ScopeTypeClosure
            | ScopeIteratorScopeType::ScopeTypeCatch
            | ScopeIteratorScopeType::ScopeTypeBlock
            | ScopeIteratorScopeType::ScopeTypeEval => {
                Self::visit_local_scope(this, visitor, mode, Self::type_(this));
            }
            ScopeIteratorScopeType::ScopeTypeModule => {
                if Self::has_scope(this) {
                    Self::visit_local_scope(this, visitor, mode, Self::type_(this));
                    return;
                }
                Self::visit_module_scope(this, visitor);
            }
            ScopeIteratorScopeType::ScopeTypeScript => {
                Self::visit_script_scope(this, visitor);
            }
            ScopeIteratorScopeType::ScopeTypeWith | ScopeIteratorScopeType::ScopeTypeGlobal => {
                unreachable!();
            }
        }
    }

    /// Set variable value and return true on success.
    pub unsafe fn set_variable_value(this: *mut Self, mut name: Handle<String>, value: DirectHandle<Object>) -> bool {
        name = Factory::internalize_string_string(Isolate::factory((*this).isolate), name);
        // Synthetic variables are compiler-introduced and not exposed to the user, so
        // they may carry values outside the JSAny type and must not be overwritten.
        if ScopeInfo::variable_is_synthetic(name.deref()) {
            return false;
        }
        match Self::type_(this) {
            ScopeIteratorScopeType::ScopeTypeGlobal | ScopeIteratorScopeType::ScopeTypeWith => {}
            ScopeIteratorScopeType::ScopeTypeEval
            | ScopeIteratorScopeType::ScopeTypeBlock
            | ScopeIteratorScopeType::ScopeTypeCatch
            | ScopeIteratorScopeType::ScopeTypeModule => {
                if Self::has_scope(this) {
                    if Self::set_local_variable_value(this, DirectHandle::<String>::from_handle(name), value) {
                        return true;
                    }
                } else {
                    if matches!(Self::type_(this), ScopeIteratorScopeType::ScopeTypeModule)
                        && Self::set_module_variable_value(this, DirectHandle::<String>::from_handle(name), value)
                    {
                        return true;
                    }
                    if Self::set_context_variable_value(this, DirectHandle::<String>::from_handle(name), value) {
                        return true;
                    }
                }
                // The varblock scope of a sloppy function with non-simple parameters
                // can hold eval-introduced variables on its context extension object.
                // Mirror visit_local_scope, which lists them.
                if Self::has_context(this)
                    && ScopeInfo::sloppy_eval_can_extend_vars(
                        Context::scope_info((*this).context.arrow().arrow()).arrow(),
                    )
                {
                    return Self::set_context_extension_value(this, DirectHandle::<String>::from_handle(name), value);
                }
                return false;
            }
            ScopeIteratorScopeType::ScopeTypeLocal | ScopeIteratorScopeType::ScopeTypeClosure => {
                if Self::has_scope(this) {
                    if Self::set_local_variable_value(this, DirectHandle::<String>::from_handle(name), value) {
                        return true;
                    }
                    if !Self::has_context(this) {
                        return false;
                    }
                } else if Self::set_context_variable_value(this, DirectHandle::<String>::from_handle(name), value) {
                    return true;
                }
                // The above functions only set variables statically declared in the
                // function. There may be eval-introduced variables. Check them in
                // set_context_extension_value.
                return Self::set_context_extension_value(this, DirectHandle::<String>::from_handle(name), value);
            }
            ScopeIteratorScopeType::ScopeTypeScript => {
                return Self::set_script_variable_value(this, DirectHandle::<String>::from_handle(name), value);
            }
        }
        false
    }

    pub unsafe fn closure_scope_has_this_reference(this: *const Self) -> bool {
        // closure_scope_index can be -1 if parsing failed.
        (*this).closure_scope_index != -1
            && !DebugScriptScope::has_this_declaration(&Self::closure_scope(this))
            && DebugScriptScope::has_this_reference(&Self::closure_scope(this))
    }

    pub unsafe fn get_source_position(this: *const Self) -> i32 {
        if !(*this).frame_inspector.is_null() {
            FrameInspector::get_source_position((*this).frame_inspector)
        } else {
            SharedFunctionInfo::ensure_source_positions_available(
                (*this).isolate,
                direct_handle_tagged::<Tagged<SharedFunctionInfo>, SharedFunctionInfo>(
                    JSFunction::shared(JSGeneratorObject::function((*this).generator.arrow().arrow()).arrow()),
                    (*this).isolate,
                ),
            );
            JSGeneratorObject::source_position((*this).generator.arrow().arrow())
        }
    }

    /// Checks whether a local/register slot is currently in its temporal dead
    /// zone. When hole-initialization bytecodes are elided
    /// (var.is_hole_initialization_elided), this uses the static source position
    /// heuristic (get_source_position() <= var.initializer_position). Note:
    /// 1. Switch statements: ParserBase::ParseSwitchStatement forces hole
    ///    initialization for all lexical locals in a switch scope so
    ///    var.is_hole_initialization_elided is false and bytecode always emits
    ///    explicit LdaTdzHole at scope entry. Uninitialized switch locals
    ///    therefore always hold an actual TdzHole, and an `undefined` runtime
    ///    value is always an initialized value.
    /// 2. Multi-binding destructuring: When hole initialization is elided,
    ///    is_local_in_tdz intentionally uses the lightweight static
    ///    get_source_position() <= var.initializer_position heuristic rather than
    ///    scanning bytecode. For multi-binding destructuring patterns (e.g.
    ///    `let [a, b = (debugger, 2)] = [undefined]`), the parser assigns the end
    ///    position of the entire declaration to all bindings in the pattern, so
    ///    earlier bindings initialized to `undefined` conservatively appear as
    ///    unavailable until the declaration finishes. This is working as
    ///    intended.
    pub unsafe fn is_local_in_tdz(this: *const Self, var: *const DebugVariableInfo, value: TaggedObject) -> bool {
        if is_the_hole_object(value) || is_tdz_hole_object(value) {
            return true;
        }
        // When hole initialization is elided (var.is_hole_initialization_elided),
        // the stack register holds `undefined` before the declaration runs instead
        // of an actual TdzHole. In that case we intentionally use the lightweight
        // static get_source_position() <= var.initializer_position heuristic rather
        // than scanning BytecodeArray and SourcePositionTable in the debugger. In
        // multi-binding destructuring declarations (`let [a, b = (debugger, 2)] =
        // [undefined]`), ParserBase::ParseVariableDeclarations assigns the end
        // position of the entire declaration as initializer_position for all
        // bindings in the pattern, so earlier bindings initialized to `undefined`
        // conservatively appear unavailable (<value unavailable>) on read-side
        // scope inspection while paused mid-declaration until the declaration
        // finishes. We consider this edge case working as intended.
        if (*var).is_hole_initialization_elided
            && is_undefined_object(value)
            && (*var).initializer_position != NO_SOURCE_POSITION
            && Self::get_source_position(this) != NO_SOURCE_POSITION
            && Self::get_source_position(this) <= (*var).initializer_position
        {
            return true;
        }
        false
    }

    pub unsafe fn visit_script_scope(this: *const Self, visitor: *const function_16) {
        let script_contexts = DirectHandle::<ScriptContextTable>::with_object(
            Context::script_context_table(
                Context::native_context((*this).context.arrow().arrow()).arrow() as *const Context
            ),
            (*this).isolate,
        );
        // Skip the first script since that just declares 'this'.
        let len = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut ScriptContextTable::length(
            script_contexts.arrow().arrow().arrow(),
            ACQUIRE_LOAD,
        ));
        for i in 1..len {
            let context = DirectHandle::<Context>::with_object(
                ScriptContextTable::get(script_contexts.arrow().arrow().arrow(), i),
                (*this).isolate,
            );
            let scope_info = DirectHandle::<ScopeInfo>::with_object(
                Context::scope_info(context.arrow().arrow().arrow()),
                (*this).isolate,
            );
            if Self::visit_context_locals(this, visitor, scope_info, context, ScopeIteratorScopeType::ScopeTypeScript) {
                return;
            }
        }
    }

    pub unsafe fn visit_module_scope(this: *const Self, visitor: *const function_16) {
        let scope_info = DirectHandle::<ScopeInfo>::with_object(
            Context::scope_info((*this).context.arrow().arrow()),
            (*this).isolate,
        );
        if Self::visit_context_locals(
            this,
            visitor,
            scope_info,
            DirectHandle::<Context>::from_handle((*this).context),
            ScopeIteratorScopeType::ScopeTypeModule,
        ) {
            return;
        }
        let module_variable_count = ScopeInfo::module_variable_count_2(scope_info.arrow().arrow().arrow());
        let module = DirectHandle::<SourceTextModule>::with_object(
            Context::module((*this).context.arrow().arrow()),
            (*this).isolate,
        );
        for i in 0..module_variable_count {
            let mut index: i32 = 0;
            let mut raw_name = <Tagged<String>>::new();
            ScopeInfo::module_variable(
                scope_info.arrow().arrow().arrow(),
                i,
                &raw mut raw_name,
                &raw mut index,
                std::ptr::null_mut::<VariableMode>(),
                std::ptr::null_mut::<InitializationFlag>(),
                std::ptr::null_mut::<MaybeAssignedFlag>(),
                std::ptr::null_mut::<i32>(),
            );
            if ScopeInfo::variable_is_synthetic(raw_name) {
                continue;
            }
            let name = handle::<Tagged<String>, String>(raw_name, (*this).isolate);
            let value = SourceTextModule::load_variable((*this).isolate, module, index);
            if function_16::call::<ScopeIteratorScopeType>(
                visitor,
                DirectHandle::<String>::from_handle(name),
                DirectHandle::<Object>::from_handle(value),
                ScopeIteratorScopeType::ScopeTypeModule,
            ) {
                return;
            }
        }
    }

    pub unsafe fn visit_context_locals(
        this: *const Self,
        visitor: *const function_16,
        scope_info: DirectHandle<ScopeInfo>,
        context: DirectHandle<Context>,
        scope_type: ScopeIteratorScopeType,
    ) -> bool {
        // Fill all context locals to the context extension.
        let range = ScopeInfo::iterate_local_names(scope_info);
        let mut begin = LocalNamesRange::<DirectHandle<ScopeInfo>>::begin(&raw const range);
        let end = LocalNamesRange::<DirectHandle<ScopeInfo>>::end(&raw const range);
        while ne::<DirectHandle<ScopeInfo>>(begin, end) {
            'next: {
                let it = LocalNamesRangeIterator::<DirectHandle<ScopeInfo>>::deref(&raw const begin);
                let name = Handle::<String>::with_object(
                    LocalNamesRangeIterator::<DirectHandle<ScopeInfo>>::name(it),
                    (*this).isolate,
                );
                if ScopeInfo::variable_is_synthetic(name.deref()) {
                    break 'next;
                }
                let context_index = ScopeInfo::context_header_length(scope_info.arrow().arrow().arrow())
                    .wrapping_add(LocalNamesRangeIterator::<DirectHandle<ScopeInfo>>::index(it));
                let value = indirect_handle_with_isolate::<Object>(
                    Context::get_context(context, context_index, (*this).isolate),
                    (*this).isolate,
                );
                if function_16::call::<ScopeIteratorScopeType>(
                    visitor,
                    DirectHandle::<String>::from_handle(name),
                    DirectHandle::<Object>::from_handle(value),
                    scope_type,
                ) {
                    return true;
                }
            }
            LocalNamesRangeIterator::<DirectHandle<ScopeInfo>>::inc(&raw mut begin);
        }
        false
    }

    pub unsafe fn visit_locals(
        this: *const Self,
        visitor: *const function_16,
        mode: ScopeIteratorMode,
        scope_type: ScopeIteratorScopeType,
    ) -> bool {
        if matches!(mode, ScopeIteratorMode::STACK)
            && DebugScriptScope::has_this_declaration(&Self::current_scope(this))
        {
            // TODO(bmeurer): We should refactor the general variable lookup
            // around "this", since the current way is rather hacky when the
            // receiver is context-allocated.
            let pair { first: this_alloc, second: this_index } =
                DebugScriptScope::receiver_info(&Self::current_scope(this));
            let receiver: Handle<Object> = if matches!(this_alloc, VariableAllocationInfo::CONTEXT) {
                handle::<TaggedObject, Object>(
                    Context::get_no_cell((*this).context.arrow().arrow(), this_index),
                    (*this).isolate,
                )
            } else if (*this).frame_inspector.is_null() {
                Handle::<Object>::from_handle::<UnionHeapNumberBigInt>(handle::<
                    TaggedUnion<UnionHeapNumberBigInt, TaggedObject>,
                    UnionHeapNumberBigInt,
                >(
                    JSGeneratorObject::receiver((*this).generator.arrow().arrow()),
                    (*this).isolate,
                ))
            } else {
                FrameInspector::get_receiver((*this).frame_inspector)
            };
            if function_16::call::<ScopeIteratorScopeType>(
                visitor,
                DirectHandle::<String>::from_handle_internalized_string(
                    FactoryBase::<Factory>::this_string::<Isolate>(
                        Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>
                    ),
                ),
                DirectHandle::<Object>::from_handle(receiver),
                scope_type,
            ) {
                return true;
            }
        }
        if DebugScriptScope::has_function_variable(&Self::current_scope(this)) {
            let pair { first: fn_alloc, second: fn_index } =
                DebugScriptScope::function_variable_info(&Self::current_scope(this));
            if !matches!(mode, ScopeIteratorMode::STACK) || !matches!(fn_alloc, VariableAllocationInfo::CONTEXT) {
                let name = DirectHandle::<String>::with_object(
                    <Tagged<String>>::from_tagged::<InternalizedString>(DebugScriptScope::function_variable_name(
                        &Self::current_scope(this),
                    )),
                    (*this).isolate,
                );
                let function_value: Handle<Object> = if Self::in_inner_scope(this) {
                    Handle::<Object>::from_handle::<JSFunction>(if (*this).frame_inspector.is_null() {
                        (*this).function
                    } else {
                        FrameInspector::get_function((*this).frame_inspector)
                    })
                } else if matches!(fn_alloc, VariableAllocationInfo::CONTEXT) && Self::has_context(this) {
                    check_lt_2!(
                        fn_index as u32,
                        Context::length((*this).context.arrow().arrow()) as u32,
                        c"static_cast<unsigned>(fn_index) < static_cast<unsigned>(context_->length())"
                    );
                    indirect_handle_with_isolate::<Object>(
                        Context::get_context(
                            DirectHandle::<Context>::from_handle((*this).context),
                            fn_index,
                            (*this).isolate,
                        ),
                        (*this).isolate,
                    )
                } else {
                    Handle::<Object>::from_handle::<OptimizedOut>(FactoryBase::<Factory>::optimized_out::<Isolate>(
                        Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
                    ))
                };
                if function_16::call::<ScopeIteratorScopeType>(
                    visitor,
                    name,
                    DirectHandle::<Object>::from_handle(function_value),
                    scope_type,
                ) {
                    return true;
                }
            }
        }
        let scope = Self::current_scope(this);
        let pair { first: args_alloc, second: args_index } = DebugScriptScope::arguments_info(&raw const scope);
        let mut i: i32 = 0;
        while i < DebugScriptScope::variable_count(&raw const scope) {
            'next: {
                let var = DebugScriptScope::variable(&raw const scope, i);
                // Create a handle for the name right away: computing the value below can
                // allocate (e.g. Context::Get boxing a double ContextCell), and the GC may
                // move the string.
                let name = DirectHandle::<InternalizedString>::with_object(var.name, (*this).isolate);
                if var.is_synthetic {
                    // We want to materialize "new.target" for debug-evaluate.
                    if !matches!(mode, ScopeIteratorMode::STACK)
                        || !String::equals(
                            name.arrow().arrow().arrow() as *const String,
                            <Tagged<String>>::from_tagged::<InternalizedString>(
                                FactoryBase::<Factory>::dot_new_target_string::<Isolate>(Isolate::factory(
                                    (*this).isolate,
                                )
                                    as *mut FactoryBase<Factory>)
                                .deref(),
                            ),
                        )
                    {
                        break 'next;
                    }
                }
                let mut index = var.index;
                let mut value = Handle::<Object>::new();
                match var.location {
                    VariableLocation::LOOKUP => {
                        unreachable!();
                    }
                    // REPL declared variables are ignored for now.
                    VariableLocation::REPL_GLOBAL | VariableLocation::UNALLOCATED => break 'next,
                    VariableLocation::PARAMETER => {
                        if !Self::in_inner_scope(this) {
                            value =
                                Handle::<Object>::from_handle::<OptimizedOut>(FactoryBase::<Factory>::optimized_out::<
                                    Isolate,
                                >(
                                    Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
                                ));
                        } else if (*this).frame_inspector.is_null() {
                            // Get the variable from the suspended generator.
                            let parameters_and_registers =
                                JSGeneratorObject::parameters_and_registers((*this).generator.arrow().arrow());
                            check_ge!(index, 0, c"index >= 0");
                            check_lt_2!(
                                index as u32,
                                *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
                                    parameters_and_registers.arrow() as *const FixedArrayBase
                                )),
                                c"static_cast<uint32_t>(index) < parameters_and_registers->ulength().value()"
                            );
                            value = handle::<TaggedObject, Object>(
                                <TaggedArrayBase<FixedArray, Object>>::get(
                                    parameters_and_registers.arrow() as *const TaggedArrayBase<FixedArray, Object>,
                                    index as u32,
                                ),
                                (*this).isolate,
                            );
                        } else if var.is_receiver {
                            value = FrameInspector::get_receiver((*this).frame_inspector);
                        } else {
                            let frame = Self::get_frame(this);
                            if JavaScriptFrame::is_unoptimized(frame) {
                                check_ge!(index, 0, c"index >= 0");
                                let _cmp = cmp_lt_impl_lhs_u32_2(
                                    index as u32,
                                    JavaScriptFrame::get_actual_argument_count(frame).max(((**(frame
                                        as *const *const CommonFrameWithJSLinkageVtable))
                                        .compute_parameters_count)(
                                        frame as *const CommonFrameWithJSLinkage,
                                    )),
                                );
                                rt::check!(_cmp, v8_fatal, c"static_cast<uint32_t>(index) < std::max(frame->GetActualArgumentCount(), frame->ComputeParametersCount())");
                            }
                            value = FrameInspector::get_parameter((*this).frame_inspector, index);
                        }
                    }
                    VariableLocation::LOCAL => {
                        if !Self::in_inner_scope(this) {
                            value =
                                Handle::<Object>::from_handle::<OptimizedOut>(FactoryBase::<Factory>::optimized_out::<
                                    Isolate,
                                >(
                                    Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
                                ));
                        } else if (*this).frame_inspector.is_null() {
                            // Get the variable from the suspended generator.
                            let parameters_and_registers =
                                JSGeneratorObject::parameters_and_registers((*this).generator.arrow().arrow());
                            let parameter_count = ScopeInfo::parameter_count(
                                SharedFunctionInfo::scope_info(
                                    JSFunction::shared((*this).function.arrow().arrow()).arrow(),
                                )
                                .arrow(),
                            );
                            index = index.wrapping_add(parameter_count);
                            check_ge!(index, 0, c"index >= 0");
                            check_lt_2!(
                                index as u32,
                                *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
                                    parameters_and_registers.arrow() as *const FixedArrayBase
                                )),
                                c"static_cast<uint32_t>(index) < parameters_and_registers->ulength().value()"
                            );
                            value = handle::<TaggedObject, Object>(
                                <TaggedArrayBase<FixedArray, Object>>::get(
                                    parameters_and_registers.arrow() as *const TaggedArrayBase<FixedArray, Object>,
                                    index as u32,
                                ),
                                (*this).isolate,
                            );
                            if Self::is_local_in_tdz(this, &raw const var, value.deref_object()) {
                                value =
                                    Handle::<Object>::from_handle::<TdzHole>(FactoryBase::<Factory>::tdz_hole_value::<
                                        Isolate,
                                    >(
                                        Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
                                    ));
                            }
                        } else {
                            let frame = Self::get_frame(this);
                            if JavaScriptFrame::is_unoptimized(frame) {
                                check_ge!(index, 0, c"index >= 0");
                                check_lt!(
                                    index,
                                    CommonFrame::compute_expressions_count(frame as *const CommonFrame),
                                    c"index < frame->ComputeExpressionsCount()"
                                );
                            }
                            value = FrameInspector::get_expression((*this).frame_inspector, index);
                            if is_optimized_out_object(value.deref_object()) {
                                // We'll rematerialize this later.
                                if matches!(args_alloc, VariableAllocationInfo::STACK) && args_index == var.index {
                                    break 'next;
                                }
                            } else if Self::is_local_in_tdz(this, &raw const var, value.deref_object()) {
                                // Variables that are `undefined` could also mean an elided hole
                                // write. We explicitly check the static scope information if we
                                // are currently stopped before the variable is actually initialized
                                // which means we are in the middle of that var's TDZ.
                                value =
                                    Handle::<Object>::from_handle::<TdzHole>(FactoryBase::<Factory>::tdz_hole_value::<
                                        Isolate,
                                    >(
                                        Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
                                    ));
                            }
                        }
                    }
                    VariableLocation::CONTEXT => 'switch: {
                        if matches!(mode, ScopeIteratorMode::STACK) {
                            break 'next;
                        }
                        if !Self::has_context(this) {
                            // If the context was not yet pushed we report the variable as
                            // unavailable.
                            value = Handle::<Object>::from_handle::<TdzHole>(FactoryBase::<Factory>::tdz_hole_value::<
                                Isolate,
                            >(
                                Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
                            ));
                            break 'switch;
                        }
                        // Context::get() only DCHECKs the index. Make sure a context that is
                        // out of sync with the parsed scope can't cause an out-of-bounds read.
                        check_lt_2!(
                            index as u32,
                            Context::length((*this).context.arrow().arrow()) as u32,
                            c"static_cast<unsigned>(index) < static_cast<unsigned>(context_->length())"
                        );
                        value = indirect_handle_with_isolate::<Object>(
                            Context::get_context(
                                DirectHandle::<Context>::from_handle((*this).context),
                                index,
                                (*this).isolate,
                            ),
                            (*this).isolate,
                        );
                    }
                    VariableLocation::MODULE => {
                        if matches!(mode, ScopeIteratorMode::STACK) {
                            break 'next;
                        }
                        // if (var->is_export()) continue;
                        let module = DirectHandle::<SourceTextModule>::with_object(
                            Context::module((*this).context.arrow().arrow()),
                            (*this).isolate,
                        );
                        value = SourceTextModule::load_variable((*this).isolate, module, var.index);
                    }
                }
                if function_16::call::<ScopeIteratorScopeType>(
                    visitor,
                    DirectHandle::<String>::from_direct_handle_internalized_string(name),
                    DirectHandle::<Object>::from_handle(value),
                    scope_type,
                ) {
                    return true;
                }
            }
            i += 1;
        }
        false
    }

    /// Retrieve the with-context extension object. If the extension object is
    /// a proxy, return an empty object.
    pub unsafe fn with_context_extension(this: *mut Self) -> Handle<JSObject> {
        check!(Context::is_with_context((*this).context.arrow().arrow()), c"context_->IsWithContext()");
        if !is_js_object_heap_object(Context::extension_receiver((*this).context.arrow().arrow()).base) {
            return Factory::new_slow_js_object_with_null_proto(Isolate::factory((*this).isolate));
        }
        handle::<Tagged<JSObject>, JSObject>(
            cast::<Tagged<JSReceiver>, Tagged<JSObject>, JSObject, JSReceiver>(Context::extension_receiver(
                (*this).context.arrow().arrow(),
            )),
            (*this).isolate,
        )
    }

    /// Create a plain JSObject which materializes the block scope for the specified
    /// block context.
    pub unsafe fn visit_local_scope(
        this: *const Self,
        visitor: *const function_16,
        mode: ScopeIteratorMode,
        scope_type: ScopeIteratorScopeType,
    ) {
        if Self::has_scope(this) {
            if Self::visit_locals(this, visitor, mode, scope_type) {
                return;
            }
            if matches!(mode, ScopeIteratorMode::STACK)
                && matches!(Self::type_(this), ScopeIteratorScopeType::ScopeTypeLocal)
            {
                // Hide |this| in arrow functions that may be embedded in other functions
                // but don't force |this| to be context-allocated. Otherwise we'd find the
                // wrong |this| value.
                if !DebugScriptScope::has_this_declaration(&Self::closure_scope(this))
                    && !DebugScriptScope::has_this_reference(&Self::closure_scope(this))
                {
                    if function_16::call::<ScopeIteratorScopeType>(
                        visitor,
                        DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::this_string::<
                            Isolate,
                        >(
                            Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
                        )),
                        DirectHandle::<Object>::from_handle_undefined(FactoryBase::<Factory>::undefined_value(
                            Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
                        )),
                        scope_type,
                    ) {
                        return;
                    }
                }
                // Add |arguments| to the function scope even if it wasn't used.
                // Currently we don't yet support materializing the arguments object of
                // suspended generators. We'd need to read the arguments out from the
                // suspended generator rather than from an activation as
                // function_get_arguments does.
                if !(*this).frame_inspector.is_null() && !DebugScriptScope::is_arrow_scope(&Self::closure_scope(this)) {
                    let pair { first: args_alloc, second: args_index } =
                        DebugScriptScope::arguments_info(&Self::closure_scope(this));
                    let mut arguments_optimized_out = false;
                    if matches!(args_alloc, VariableAllocationInfo::NONE) {
                        let mut i: i32 = 0;
                        while i < DebugScriptScope::variable_count(&Self::closure_scope(this)) {
                            let var = DebugScriptScope::variable(&Self::closure_scope(this), i);
                            if var.name.base.base.eq(FactoryBase::<Factory>::arguments_string_2::<Isolate>(
                                Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
                            )
                            .deref()
                            .base
                            .base)
                            {
                                if matches!(var.mode, VariableMode::Var)
                                    && matches!(var.location, VariableLocation::UNALLOCATED)
                                {
                                    arguments_optimized_out = true;
                                }
                                break;
                            }
                            i += 1;
                        }
                    }
                    let frame = Self::get_frame(this);
                    if !arguments_optimized_out && matches!(args_alloc, VariableAllocationInfo::STACK) {
                        if JavaScriptFrame::is_unoptimized(frame) {
                            check_ge!(args_index, 0, c"args_index >= 0");
                            check_lt!(
                                args_index,
                                CommonFrame::compute_expressions_count(frame as *const CommonFrame),
                                c"args_index < frame->ComputeExpressionsCount()"
                            );
                        }
                        arguments_optimized_out = is_optimized_out_object(
                            FrameInspector::get_expression((*this).frame_inspector, args_index).deref_object(),
                        );
                    }
                    if arguments_optimized_out {
                        let arguments = Accessors::function_get_arguments(
                            frame,
                            FrameInspector::inlined_frame_index((*this).frame_inspector),
                        );
                        if function_16::call::<ScopeIteratorScopeType>(
                            visitor,
                            DirectHandle::<String>::from_handle_internalized_string(
                                FactoryBase::<Factory>::arguments_string_2::<Isolate>(
                                    Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
                                ),
                            ),
                            DirectHandle::<Object>::from_handle_js_object(arguments),
                            scope_type,
                        ) {
                            return;
                        }
                    }
                }
            }
        } else {
            let scope_info = DirectHandle::<ScopeInfo>::with_object(
                Context::scope_info((*this).context.arrow().arrow()),
                (*this).isolate,
            );
            if Self::visit_context_locals(
                this,
                visitor,
                scope_info,
                DirectHandle::<Context>::from_handle((*this).context),
                scope_type,
            ) {
                return;
            }
        }
        if matches!(mode, ScopeIteratorMode::ALL) && Self::has_context(this) {
            if !ScopeInfo::sloppy_eval_can_extend_vars(Context::scope_info((*this).context.arrow().arrow()).arrow()) {
                return;
            }
            if Context::extension_object((*this).context.arrow().arrow()).base.is_null() {
                return;
            }
            let extension = DirectHandle::<JSObject>::with_object(
                Context::extension_object((*this).context.arrow().arrow()),
                (*this).isolate,
            );
            let keys = DirectHandle::<FixedArray>::from_handle(
                KeyAccumulator::get_keys_isolate(
                    (*this).isolate,
                    DirectHandle::<JSReceiver>::from_direct_handle_js_object(extension),
                    KeyCollectionMode::OwnOnly,
                    ENUMERABLE_STRINGS,
                    GetKeysConversion::ConvertToString,
                    false,
                    true,
                )
                .to_handle_checked(),
            );
            let keys_len = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
                keys.arrow().arrow().arrow() as *const FixedArrayBase,
            ));
            for i in 0..keys_len {
                // Names of variables introduced by eval are strings.
                let key = Handle::<String>::with_object(
                    cast::<TaggedObject, Tagged<String>, String, Object>(<TaggedArrayBase<FixedArray, Object>>::get(
                        keys.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                        i,
                    )),
                    (*this).isolate,
                );
                let value = JSReceiver::get_data_property_isolate(
                    (*this).isolate,
                    DirectHandle::<JSReceiver>::from_direct_handle_js_object(extension),
                    DirectHandle::<Name>::from_handle_string(key),
                    StrongAlias::<AllowAllocationTag, bool>::from_move(true),
                );
                if function_16::call::<ScopeIteratorScopeType>(
                    visitor,
                    DirectHandle::<String>::from_handle(key),
                    DirectHandle::<Object>::from_handle(value),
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
    ///   NotAssigned (NoCell) slot in a ContextCell (leaking a raw ContextCell to
    ///   JS).
    /// - Stack and suspended-generator VariableLocation::LOCAL registers only emit
    ///   TdzHole when a path before or across the initializer can read the
    ///   register (Variable::binding_needs_init()); otherwise TdzHole
    ///   initialization is elided and the register holds `undefined` until the
    ///   initializer runs.
    /// - Calling is_local_in_tdz here falsely rejected valid debugger writes to
    ///   already-initialized `undefined` locals (such as in switch scopes where
    ///   initializer_position is MAX_INT, or earlier bindings in multi-binding
    ///   destructuring declarations where initializer_position is the end of the
    ///   declaration).
    /// - Working as intended (WAI): While overwriting `undefined` with another
    ///   value in an elided-TDZ register via set_local_variable_value is
    ///   theoretically observable (e.g. to a subsequent debugger read via
    ///   visit_locals / DebugEvaluate::Local before the initializer runs, since
    ///   is_local_in_tdz only checks IsUndefined(value)), it cannot violate VM,
    ///   compiler, deoptimization, or ContextCell invariants and is overwritten
    ///   when the initializer executes. We intentionally do not care about this
    ///   edge case and consider it working as intended.
    pub unsafe fn set_local_variable_value(
        this: *mut Self,
        variable_name: DirectHandle<String>,
        new_value: DirectHandle<Object>,
    ) -> bool {
        let internalized_name = checked_cast_tagged::<
            String,
            Tagged<InternalizedString>,
            InternalizedString,
            CastTraitsInternalizedString,
            (),
        >(variable_name.deref());
        let scope = Self::current_scope(this);
        let mut i: i32 = 0;
        while i < DebugScriptScope::variable_count(&raw const scope) {
            let var = DebugScriptScope::variable(&raw const scope, i);
            if var.name.base.base.eq(internalized_name.base.base) {
                let mut index = var.index;
                match var.location {
                    VariableLocation::LOOKUP | VariableLocation::UNALLOCATED => {
                        // Drop assignments to unallocated locals.
                        return false;
                    }
                    VariableLocation::REPL_GLOBAL => {
                        // Assignments to REPL declared variables are ignored for now.
                        return false;
                    }
                    VariableLocation::PARAMETER => {
                        if !Self::in_inner_scope(this) || var.is_receiver {
                            return false;
                        }
                        if (*this).frame_inspector.is_null() {
                            // Set the variable in the suspended generator.
                            let parameters_and_registers = DirectHandle::<FixedArray>::with_object(
                                JSGeneratorObject::parameters_and_registers((*this).generator.arrow().arrow()),
                                (*this).isolate,
                            );
                            check_ge!(index, 0, c"index >= 0");
                            check_lt_2!(
                                index as u32,
                                *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
                                    parameters_and_registers.arrow().arrow().arrow() as *const FixedArrayBase
                                )),
                                c"static_cast<uint32_t>(index) < parameters_and_registers->ulength().value()"
                            );
                            <TaggedArrayBase<FixedArray, Object>>::set_value(
                                parameters_and_registers.arrow().arrow().arrow()
                                    as *mut TaggedArrayBase<FixedArray, Object>,
                                index as u32,
                                new_value.deref_object(),
                                DEFAULT_MODE,
                            );
                        } else {
                            let frame = Self::get_frame(this);
                            if !JavaScriptFrame::is_unoptimized(frame) {
                                return false;
                            }
                            JavaScriptFrame::set_parameter_value(frame, index, new_value.deref_object());
                        }
                        return true;
                    }
                    VariableLocation::LOCAL => {
                        if !Self::in_inner_scope(this) {
                            return false;
                        }
                        if (*this).frame_inspector.is_null() {
                            // Set the variable in the suspended generator.
                            let parameter_count = ScopeInfo::parameter_count(
                                SharedFunctionInfo::scope_info(
                                    JSFunction::shared((*this).function.arrow().arrow()).arrow(),
                                )
                                .arrow(),
                            );
                            index = index.wrapping_add(parameter_count);
                            let parameters_and_registers = DirectHandle::<FixedArray>::with_object(
                                JSGeneratorObject::parameters_and_registers((*this).generator.arrow().arrow()),
                                (*this).isolate,
                            );
                            check_ge!(index, 0, c"index >= 0");
                            check_lt_2!(
                                index as u32,
                                *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
                                    parameters_and_registers.arrow().arrow().arrow() as *const FixedArrayBase
                                )),
                                c"static_cast<uint32_t>(index) < parameters_and_registers->ulength().value()"
                            );
                            let current_val = <TaggedArrayBase<FixedArray, Object>>::get(
                                parameters_and_registers.arrow().arrow().arrow()
                                    as *const TaggedArrayBase<FixedArray, Object>,
                                index as u32,
                            );
                            // Intentional: set_local_variable_value intentionally checks only
                            // actual hole values (IsTheHole / is_tdz_hole) and does not call
                            // is_local_in_tdz:
                            // 1. Context, script, and module lexical slots never elide TdzHole
                            //    initialization, and writing over TdzHole via Context::Set
                            //    would wrap a NotAssigned (NoCell) slot in a ContextCell
                            //    (leaking a raw ContextCell to JS).
                            // 2. Stack and suspended-generator VariableLocation::LOCAL
                            //    registers only emit TdzHole when a path before or across the
                            //    initializer can read the register
                            //    (Variable::binding_needs_init()); otherwise TdzHole
                            //    initialization is elided and the register holds `undefined`
                            //    until the initializer runs.
                            // 3. Calling IsLocalInTdz here falsely rejected valid debugger
                            //    writes to already-initialized `undefined` locals (such as in
                            //    switch scopes where initializer_position is MAX_INT, or
                            //    earlier bindings in multi-binding destructuring declarations
                            //    where initializer_position is the end of the declaration).
                            // 4. Working as intended (WAI): While overwriting `undefined` with
                            //    another value in an elided-TDZ register via
                            //    set_local_variable_value is theoretically observable (e.g. to a
                            //    subsequent debugger read via visit_locals /
                            //    DebugEvaluate::Local before the initializer runs, since
                            //    is_local_in_tdz only checks IsUndefined(value)), it cannot
                            //    violate VM, compiler, deoptimization, or ContextCell
                            //    invariants and is overwritten when the initializer executes.
                            //    We intentionally do not care about this edge case and consider
                            //    it working as intended.
                            if is_the_hole_object(current_val) || is_tdz_hole_object(current_val) {
                                return false;
                            }
                            <TaggedArrayBase<FixedArray, Object>>::set_value(
                                parameters_and_registers.arrow().arrow().arrow()
                                    as *mut TaggedArrayBase<FixedArray, Object>,
                                index as u32,
                                new_value.deref_object(),
                                DEFAULT_MODE,
                            );
                        } else {
                            // Set the variable on the stack.
                            let frame = Self::get_frame(this);
                            if !JavaScriptFrame::is_unoptimized(frame) {
                                return false;
                            }
                            check_ge!(index, 0, c"index >= 0");
                            check_lt!(
                                index,
                                CommonFrame::compute_expressions_count(frame as *const CommonFrame),
                                c"index < frame->ComputeExpressionsCount()"
                            );
                            let current_val = DirectHandle::<Object>::from_handle(FrameInspector::get_expression(
                                (*this).frame_inspector,
                                index,
                            ));
                            if is_optimized_out_object(current_val.deref_object()) {
                                return false;
                            }
                            // Intentional: As explained above, check only actual hole values
                            // for stack registers.
                            if is_the_hole_object(current_val.deref_object())
                                || is_tdz_hole_object(current_val.deref_object())
                            {
                                return false;
                            }
                            CommonFrame::set_expression(frame as *mut CommonFrame, index, new_value.deref_object());
                        }
                        return true;
                    }
                    VariableLocation::CONTEXT => {
                        if !Self::has_context(this) {
                            return false;
                        }
                        // We know of at least one open bug where the context and scope chain
                        // don't match (https://crbug.com/753338).
                        // Skip the write if the context's ScopeInfo doesn't know anything
                        // about this variable.
                        let mut lookup_result = rt::room!(VariableLookupResult);
                        if ScopeInfo::context_slot_index_with_lookup_result(
                            Context::scope_info((*this).context.arrow().arrow()).arrow(),
                            variable_name.deref(),
                            &raw mut lookup_result,
                        ) != index
                        {
                            return false;
                        }
                        check_lt_2!(
                            index as u32,
                            Context::length((*this).context.arrow().arrow()) as u32,
                            c"static_cast<unsigned>(index) < static_cast<unsigned>(context_->length())"
                        );
                        if Context::is_element_tdz_hole((*this).context.arrow().arrow(), index) {
                            return false;
                        }
                        Context::set_context(
                            DirectHandle::<Context>::from_handle((*this).context),
                            index,
                            new_value,
                            (*this).isolate,
                        );
                        if matches!(lookup_result.maybe_assigned_flag, MaybeAssignedFlag::NotAssigned) {
                            // Mutating a NotAssigned context slot via the debugger invalidates
                            // compiler assumptions that NotAssigned slots are immutable.
                            Isolate::mark_context_slot_not_assigned_is_unreliable((*this).isolate);
                        }
                        return true;
                    }
                    VariableLocation::MODULE => {
                        if !Self::has_context(this) || !DebugVariableInfo::is_export(&raw const var) {
                            return false;
                        }
                        let module = DirectHandle::<SourceTextModule>::with_object(
                            Context::module((*this).context.arrow().arrow()),
                            (*this).isolate,
                        );
                        let current_val =
                            Cell::value(SourceTextModule::get_cell(module.arrow().arrow().arrow(), var.index).arrow());
                        if is_the_hole_object(current_val) || is_tdz_hole_object(current_val) {
                            return false;
                        }
                        SourceTextModule::store_variable(module, var.index, new_value);
                        return true;
                    }
                }
            }
            i += 1;
        }
        false
    }

    pub unsafe fn set_context_extension_value(
        this: *mut Self,
        variable_name: DirectHandle<String>,
        new_value: DirectHandle<Object>,
    ) -> bool {
        if !Context::has_extension((*this).context.arrow().arrow()) {
            return false;
        }
        let ext = DirectHandle::<JSObject>::with_object(
            Context::extension_object((*this).context.arrow().arrow()),
            (*this).isolate,
        );
        rt::local!(
            it = LookupIterator::construct(
                (*this).isolate,
                DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_object(ext),
                DirectHandle::<Name>::from_direct_handle(variable_name),
                LookupIteratorConfiguration::OWN
            )
        );
        let maybe = JSReceiver::has_property(it);
        if !Maybe::<bool>::from_just(&raw const maybe) {
            return false;
        }
        check!(
            Maybe::<bool>::to_checked(&Object::set_data_property(it, new_value)),
            c"Object::SetDataProperty(&it, new_value).ToChecked()"
        );
        true
    }

    pub unsafe fn set_context_variable_value(
        this: *mut Self,
        variable_name: DirectHandle<String>,
        new_value: DirectHandle<Object>,
    ) -> bool {
        let mut lookup_result = rt::room!(VariableLookupResult);
        let slot_index = ScopeInfo::context_slot_index_with_lookup_result(
            Context::scope_info((*this).context.arrow().arrow()).arrow(),
            variable_name.deref(),
            &raw mut lookup_result,
        );
        if slot_index < 0 {
            return false;
        }
        check_lt_2!(
            slot_index as u32,
            Context::length((*this).context.arrow().arrow()) as u32,
            c"static_cast<unsigned>(slot_index) < static_cast<unsigned>(context_->length())"
        );
        if Context::is_element_tdz_hole((*this).context.arrow().arrow(), slot_index) {
            return false;
        }
        Context::set_context(
            DirectHandle::<Context>::from_handle((*this).context),
            slot_index,
            new_value,
            (*this).isolate,
        );
        if matches!(lookup_result.maybe_assigned_flag, MaybeAssignedFlag::NotAssigned) {
            // Mutating a NotAssigned context slot via the debugger invalidates
            // compiler assumptions that NotAssigned slots are immutable.
            Isolate::mark_context_slot_not_assigned_is_unreliable((*this).isolate);
        }
        true
    }

    pub unsafe fn set_module_variable_value(
        this: *mut Self,
        variable_name: DirectHandle<String>,
        new_value: DirectHandle<Object>,
    ) -> bool {
        let mut mode = VariableMode::Let;
        let mut init_flag = InitializationFlag::NeedsInitialization;
        let mut maybe_assigned_flag = MaybeAssignedFlag::NotAssigned;
        let cell_index = ScopeInfo::module_index(
            Context::scope_info((*this).context.arrow().arrow()).arrow(),
            variable_name.deref(),
            &raw mut mode,
            &raw mut init_flag,
            &raw mut maybe_assigned_flag,
            std::ptr::null_mut::<i32>(),
        );
        // Setting imports is currently not supported.
        if !matches!(SourceTextModuleDescriptor::get_cell_index_kind(cell_index), CellIndexKind::Export) {
            return false;
        }
        let module = DirectHandle::<SourceTextModule>::with_object(
            Context::module((*this).context.arrow().arrow()),
            (*this).isolate,
        );
        let current_val = Cell::value(SourceTextModule::get_cell(module.arrow().arrow().arrow(), cell_index).arrow());
        if is_the_hole_object(current_val) || is_tdz_hole_object(current_val) {
            return false;
        }
        SourceTextModule::store_variable(module, cell_index, new_value);
        true
    }

    pub unsafe fn set_script_variable_value(
        this: *mut Self,
        variable_name: DirectHandle<String>,
        new_value: DirectHandle<Object>,
    ) -> bool {
        let script_contexts = DirectHandle::<ScriptContextTable>::with_object(
            Context::script_context_table(
                Context::native_context((*this).context.arrow().arrow()).arrow() as *const Context
            ),
            (*this).isolate,
        );
        let mut lookup_result = rt::room!(VariableLookupResult);
        if ScriptContextTable::lookup(script_contexts.arrow().arrow().arrow(), variable_name, &raw mut lookup_result) {
            let script_context = DirectHandle::<Context>::with_object(
                ScriptContextTable::get(script_contexts.arrow().arrow().arrow(), lookup_result.context_index),
                (*this).isolate,
            );
            check_lt_2!(
                lookup_result.slot_index as u32,
                Context::length(script_context.arrow().arrow().arrow()) as u32,
                c"static_cast<unsigned>(lookup_result.slot_index) < static_cast<unsigned>(script_context->length())"
            );
            if Context::is_element_tdz_hole(script_context.arrow().arrow().arrow(), lookup_result.slot_index) {
                return false;
            }
            Context::set_context(script_context, lookup_result.slot_index, new_value, (*this).isolate);
            if matches!(lookup_result.maybe_assigned_flag, MaybeAssignedFlag::NotAssigned) {
                // Mutating a NotAssigned context slot via the debugger invalidates
                // compiler assumptions that NotAssigned slots are immutable.
                Isolate::mark_context_slot_not_assigned_is_unreliable((*this).isolate);
            }
            return true;
        }
        false
    }
}
