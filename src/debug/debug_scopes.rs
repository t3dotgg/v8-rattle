// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/debug/debug-scopes.cc, src/debug/debug-scopes.h

use crate::include::v8_maybe::just;
use crate::lib::functional::function_12;
use crate::lib::optional::{NULLOPT, optional_3};
use crate::lib::utility::pair;
use crate::src::ast::modules::{CellIndexKind, SourceTextModuleDescriptor};
use crate::src::base::logging::{check, check_ge, check_implies, check_lt, unreachable, v8_fatal};
use crate::src::base::strong_alias::AllowAllocation;
use crate::src::builtins::accessors::Accessors;
use crate::src::common::globals::{
    ACQUIRE_LOAD, AllocationHint, AllocationType, InitializationFlag, MaybeAssignedFlag, NO_SOURCE_POSITION, ScopeType,
    ShouldThrow, VariableAllocationInfo, VariableLocation, VariableMode,
};
use crate::src::debug::debug::BreakLocation;
use crate::src::debug::debug_frames::FrameInspector;
use crate::src::debug::debug_scope_info::{
    DebugScriptScope, DebugVariableInfo, ensure_debug_script_scope_info, find_closure_scope, find_eval_outer_scope,
    find_innermost_scope, is_debugger_visible_parent,
};
use crate::src::execution::frames::JavaScriptFrame;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{
    DirectHandle, Handle, Handle_2, direct_handle_tagged, handle, indirect_handle_with_isolate,
};
use crate::src::objects::casting::{cast, checked_cast_tagged};
use crate::src::objects::contexts::{Context, ContextField, ScriptContextTable};
use crate::src::objects::debug_objects::DebugScriptScopeInfo;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray};
use crate::src::objects::heap_object::{
    CastTraitsInternalizedString, HeapObject, is_context, is_js_object_heap_object, is_native_context_heap_object,
};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_generator::JSGeneratorObject;
use crate::src::objects::js_objects::{JSGlobalProxy, JSObject, JSReceiver};
use crate::src::objects::keys::{GetKeysConversion, KeyAccumulator, KeyCollectionMode};
use crate::src::objects::lookup::{LookupIterator, LookupIteratorConfiguration};
use crate::src::objects::objects::Object;
use crate::src::objects::oddball_predicates::{
    is_optimized_out_object, is_stale_register_object, is_tdz_hole_object, is_the_hole_object, is_undefined,
    is_undefined_object,
};
use crate::src::objects::property_details::{ENUMERABLE_STRINGS, NONE};
use crate::src::objects::scope_info::{ScopeInfo, VariableLookupResult, ne};
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::source_text_module::SourceTextModule;
use crate::src::objects::string::{InternalizedString, String};
use crate::src::objects::tagged::{Tagged, TaggedObject};
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::objects::fixed_array::TaggedArrayBase, src::objects::heap_object::is_string};

/// Iterate over the actual scopes visible from a stack frame or from a closure.
/// The iteration proceeds from the innermost visible nested scope outwards.
/// All scopes are backed by an actual context except the local scope,
/// which is inserted "artificially" in the context chain.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopeIterator {
    pub isolate: Ptr<Isolate>,
    pub frame_inspector: Ptr<FrameInspector>,
    pub generator: Handle_2<JSGeneratorObject>,
    /// The currently-executing function from the inspected frame, or null if this
    /// ScopeIterator has already iterated to any Scope outside that function.
    pub function: Handle_2<JSFunction>,
    pub context: Handle_2<Context>,
    /// The script and serialized scope tree containing the current scope. These
    /// start out as the paused script and move on to the caller's script when
    /// iteration leaves the root scope of a direct eval script.
    /// `current_scope_index` indexes into `debug_scope_info` and is set to -1
    /// once iteration leaves the outermost scope tree.
    /// `start_scope_index` and `closure_scope_index` always index into the
    /// paused script's scope tree.
    pub script: Handle_2<Script>,
    pub debug_scope_info: Handle_2<DebugScriptScopeInfo>,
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
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::ScopeTypeModule as u32 {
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
    pub unsafe fn done(&self) -> bool { self.context.base.is_null() }

    #[inline]
    pub unsafe fn get_script(&self) -> DirectHandle<Script> { DirectHandle::from_handle(self.script) }

    /// Whether the current scope is backed by a scope in `debug_scope_info`.
    #[inline]
    pub unsafe fn has_scope(&self) -> bool { self.current_scope_index != -1 }

    /// Whether the current scope is backed by `debug_scope_info` and belongs to
    /// the paused function (i.e. its stack-allocated variables are available).
    #[inline]
    pub unsafe fn in_inner_scope(&self) -> bool { !self.function.base.is_null() && self.has_scope() }

    #[inline]
    pub unsafe fn needs_and_has_context(&self) -> bool { self.needs_context() && self.has_context() }

    #[inline]
    // DCHECK(has_context());
    pub unsafe fn current_context(&self) -> Handle_2<Context> { self.context }

    #[inline]
    pub unsafe fn current_debug_scope(&self) -> optional_3<DebugScriptScope> {
        if self.current_scope_index == -1 {
            return optional_3::from_nullopt_t(NULLOPT);
        }
        optional_3::from_value(self.current_scope())
    }

    /// Returns the innermost runtime context at the current position. Unlike
    /// current_context(), this is also valid for scopes without their own context.
    #[inline]
    pub unsafe fn evaluation_context(&self) -> Handle_2<Context> { self.context }

    #[inline]
    pub unsafe fn current_scope(&self) -> DebugScriptScope {
        DebugScriptScope::from_index(DirectHandle::from_handle(self.debug_scope_info), self.current_scope_index)
    }

    #[inline]
    pub unsafe fn closure_scope(&self) -> DebugScriptScope {
        DebugScriptScope::from_index(DirectHandle::from_handle(self.debug_scope_info), self.closure_scope_index)
    }

    #[inline]
    pub unsafe fn get_frame(&self) -> Ptr<JavaScriptFrame> { self.frame_inspector.javascript_frame() }
}

impl rt::Destroy for ScopeIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScopeIterator) { ScopeIterator::destroy(&*this) }
}

impl ScopeIterator {
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, frame_inspector: Ptr<FrameInspector>) {
        self.m().isolate = isolate;
        self.m().frame_inspector = frame_inspector;
        self.m().generator = Handle_2::<JSGeneratorObject>::new();
        self.m().function = self.frame_inspector.get_function();
        self.m().context = Handle_2::<Context>::new();
        self.m().script = self.frame_inspector.get_script();
        self.m().debug_scope_info = Handle_2::<DebugScriptScopeInfo>::new();
        self.m().start_scope_index = -1;
        self.m().closure_scope_index = -1;
        self.m().current_scope_index = -1;
        self.m().seen_script_scope = false;
        self.m().ignore_nested_scopes = false;
        if !is_context(frame_inspector.get_context().deref_object()) {
            // Optimized frame, context or function cannot be materialized. Give up.
            return;
        }
        self.m().context = cast::<Context, Object, _, Handle_2<Context>>(frame_inspector.get_context());
        // We should not instantiate a ScopeIterator for wasm frames.
        // DCHECK_NE(Script::Type::Wasm, frame_inspector->get_script()->type());
        self.try_parse_and_retrieve_scopes();
    }

    pub unsafe fn destroy(&self) {}

    /// Similar to JSFunction::GetName return the function's name or it's inferred
    /// name.
    pub unsafe fn get_function_debug_name(&self) -> DirectHandle<Object, Handle<Object>> {
        if !self.function.base.is_null() {
            return DirectHandle::from_direct_handle(JSFunction::get_debug_name(
                self.isolate,
                DirectHandle::from_handle(self.function),
                AllowAllocation::new(true),
            ));
        }
        if self.has_scope() {
            // If the enclosing function has no context, `context->closure_context()`
            // belongs to some further outer function and can't be used for the name.
            let mut scope = optional_3::from_value(self.current_scope());
            while scope.base.has_value_2() && !scope.arrow_mut_2().is_function_scope() {
                scope = scope.arrow_mut_2().parent();
            }
            if !scope.base.has_value_2() || !scope.arrow_mut_2().needs_context() {
                return DirectHandle::from_handle_undefined(self.isolate.factory().undefined_value());
            }
        }
        if !is_native_context_heap_object(self.context.deref().base) {
            let closure_info = self.context.closure_context().scope_info();
            let debug_name = <DirectHandle<String>>::with_object(closure_info.function_debug_name(), self.isolate);
            if debug_name.length() > 0 {
                return DirectHandle::from_direct_handle(debug_name);
            }
        }
        DirectHandle::from_handle_undefined(self.isolate.factory().undefined_value())
    }

    pub unsafe fn construct_with_function(&self, isolate: Ptr<Isolate>, function: DirectHandle<JSFunction>) {
        self.m().isolate = isolate;
        self.m().frame_inspector = Ptr::null();
        self.m().generator = Handle_2::<JSGeneratorObject>::new();
        self.m().function = Handle_2::<JSFunction>::new();
        self.m().context = Handle_2::with_object(function.context(), isolate);
        self.m().script = Handle_2::<Script>::new();
        self.m().debug_scope_info = Handle_2::<DebugScriptScopeInfo>::new();
        self.m().start_scope_index = -1;
        self.m().closure_scope_index = -1;
        self.m().current_scope_index = -1;
        self.m().seen_script_scope = false;
        self.m().ignore_nested_scopes = false;
        if !function.shared().is_subject_to_debugging() {
            self.m().context = Handle_2::<Context>::new();
            return;
        }
        self.m().script = handle::<_, Handle_2<Script>>(
            cast::<Script, HeapObject, _, Tagged<Script>>(function.shared().script()),
            isolate,
        );
        self.unwrap_evaluation_context();
    }

    pub unsafe fn construct_with_generator(&self, isolate: Ptr<Isolate>, generator: Handle_2<JSGeneratorObject>) {
        self.m().isolate = isolate;
        self.m().frame_inspector = Ptr::null();
        self.m().generator = generator;
        self.m().function = Handle_2::with_object(generator.function(), isolate);
        self.m().context = Handle_2::with_object(generator.context(), isolate);
        self.m().script = Handle_2::with_object(
            cast::<Script, HeapObject, _, Tagged<Script>>(self.function.shared().script()),
            isolate,
        );
        self.m().debug_scope_info = Handle_2::<DebugScriptScopeInfo>::new();
        self.m().start_scope_index = -1;
        self.m().closure_scope_index = -1;
        self.m().current_scope_index = -1;
        self.m().seen_script_scope = false;
        self.m().ignore_nested_scopes = false;
        check!(self.function.shared().is_subject_to_debugging(), c"function_->shared()->IsSubjectToDebugging()");
        self.try_parse_and_retrieve_scopes();
    }

    /// Restart to the first scope and context.
    pub unsafe fn restart(&self) {
        rt::dcheck!(!self.frame_inspector.is_null());
        self.m().function = self.frame_inspector.get_function();
        self.m().context = cast::<Context, Object, _, Handle_2<Context>>(self.frame_inspector.get_context());
        // Iteration may have moved on to the caller's script of a direct eval.
        self.m().script = self.frame_inspector.get_script();
        self.m().debug_scope_info =
            ensure_debug_script_scope_info(self.isolate, DirectHandle::from_handle(self.script));
        self.m().current_scope_index = self.start_scope_index;
        rt::dcheck!(self.current_scope_index != -1);
        if self.ignore_nested_scopes {
            self.unwind_to_closure_context();
        }
        self.unwrap_evaluation_context();
        self.m().seen_script_scope = false;
    }

    pub unsafe fn try_parse_and_retrieve_scopes(&self) {
        // Catch the case when the debugger stops in an internal function.
        let shared_info = <DirectHandle<SharedFunctionInfo>>::with_object(self.function.shared(), self.isolate);
        if is_undefined(shared_info.script()) {
            self.m().start_scope_index = -1;
            self.m().closure_scope_index = -1;
            self.m().current_scope_index = self.closure_scope_index;
            self.m().context = handle::<_, Handle_2<Context>>(self.function.context(), self.isolate);
            self.m().function = Handle_2::<JSFunction>::new();
            return;
        }
        let mut ignore_nested_scopes = false;
        if shared_info.has_break_info(self.isolate) && !self.frame_inspector.is_null() {
            // The source position at return is always the end of the function,
            // which is not consistent with the current scope chain. Therefore all
            // nested with, catch and block contexts are skipped, and we can only
            // inspect the function scope.
            // This can only happen if we set a break point inside right before the
            // return, which requires a debug info to be available.
            let debug_info = Handle_2::with_object(shared_info.get_debug_info(self.isolate), self.isolate);
            // Find the break point where execution has stopped.
            let location = BreakLocation::from_frame(debug_info, self.get_frame());
            ignore_nested_scopes = location.is_return();
        }
        let script = <DirectHandle<Script>>::with_object(
            cast::<Script, HeapObject, _, Tagged<Script>>(shared_info.script()),
            self.isolate,
        );
        self.m().debug_scope_info = ensure_debug_script_scope_info(self.isolate, script);
        if self.debug_scope_info.base.is_null() {
            // A failed reparse indicates that the preparser has diverged from the
            // parser, that the preparse data given to the initial parse was faulty, or
            // a stack overflow.
            // Silently fail by presenting an empty context chain.
            self.m().context = Handle_2::<Context>::new();
            return;
        }
        let debug_closure_scope =
            find_closure_scope(DirectHandle::from_handle(self.debug_scope_info), shared_info.deref());
        if !debug_closure_scope.base.has_value_2() {
            self.m().context = Handle_2::<Context>::new();
            return;
        }
        self.m().closure_scope_index = debug_closure_scope.arrow_mut_2().scope_index();
        self.m().start_scope_index =
            find_innermost_scope(*debug_closure_scope.deref_mut(), self.get_source_position()).scope_index();
        self.m().current_scope_index = self.start_scope_index;
        if ignore_nested_scopes {
            self.m().ignore_nested_scopes = true;
            self.m().current_scope_index = self.closure_scope_index;
            self.m().start_scope_index = self.current_scope_index;
            self.unwind_to_closure_context();
        }
        self.unwrap_evaluation_context();
    }

    pub unsafe fn unwind_to_closure_context(&self) {
        rt::dcheck!(self.ignore_nested_scopes);
        rt::dcheck!(self.current_scope_index == self.closure_scope_index);
        // ignore_nested_scopes is only used for the return-position breakpoint,
        // so we can safely assume that the closure context for the current
        // function exists if it needs one. The `Return` bytecode does not pop
        // block, catch or with contexts, so the frame's context may still be one
        // of those. If the closure scope doesn't need a context, the scopes outside
        // of it start with the function's context.
        if self.closure_scope().needs_context() {
            self.m().context = handle::<_, Handle_2<Context>>(self.context.closure_context(), self.isolate);
        } else {
            self.m().context = handle::<_, Handle_2<Context>>(self.function.context(), self.isolate);
        }
    }

    pub unsafe fn unwrap_evaluation_context_with_context(context: Tagged<Context>) -> Tagged<Context> {
        if !context.is_debug_evaluate_context() {
            return context;
        }
        let mut current = context;
        loop {
            let wrapped = current.get_no_cell(ContextField::WRAPPED_CONTEXT_INDEX as i32);
            if is_context(wrapped) {
                current = cast::<Context, Object, _, Tagged<Context>>(wrapped);
            } else {
                // DCHECK(!current->previous().is_null());
                current = current.previous();
            }
            if !current.is_debug_evaluate_context() {
                break;
            }
        }
        current
    }

    pub unsafe fn unwrap_evaluation_context(&self) {
        self.m().context = handle::<_, Handle_2<Context>>(
            Self::unwrap_evaluation_context_with_context(self.context.deref()),
            self.isolate,
        );
    }

    pub unsafe fn materialize_scope_details(&self) -> DirectHandle<JSObject> {
        // Calculate the size of the result.
        let details = <DirectHandle<FixedArray>>::from_handle(self.isolate.factory().new_fixed_array(
            Self::SCOPE_DETAILS_SIZE as u32,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        // Fill in scope details.
        details.set(Self::SCOPE_DETAILS_TYPE_INDEX as u32, Smi::from_int(self.type_() as i32));
        let scope_object = <DirectHandle<JSObject>>::from_handle(self.scope_object(ScopeIteratorMode::ALL));
        details.set_value(
            Self::SCOPE_DETAILS_OBJECT_INDEX as u32,
            TaggedObject::from_tagged_impl(scope_object.deref().base.base),
            DEFAULT_MODE,
        );
        if matches!(self.type_(), ScopeIteratorScopeType::ScopeTypeGlobal)
            || matches!(self.type_(), ScopeIteratorScopeType::ScopeTypeScript)
        {
            return DirectHandle::from_handle_js_array(self.isolate.factory().new_js_array_with_elements(
                DirectHandle::from_direct_handle_fixed_array(details),
                ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
                AllocationType::Young,
            ));
        } else if self.has_context() {
            let closure_name = self.get_function_debug_name();
            details.set_value(Self::SCOPE_DETAILS_NAME_INDEX as u32, closure_name.deref_object(), DEFAULT_MODE);
            details.set(Self::SCOPE_DETAILS_START_POSITION_INDEX as u32, Smi::from_int(self.start_position()));
            details.set(Self::SCOPE_DETAILS_END_POSITION_INDEX as u32, Smi::from_int(self.end_position()));
            if self.in_inner_scope() {
                details.set_value(
                    Self::SCOPE_DETAILS_FUNCTION_INDEX as u32,
                    TaggedObject::from_tagged_impl(self.function.deref().base.base),
                    DEFAULT_MODE,
                );
            }
        }
        DirectHandle::from_handle_js_array(self.isolate.factory().new_js_array_with_elements(
            DirectHandle::from_direct_handle_fixed_array(details),
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            AllocationType::Young,
        ))
    }

    pub unsafe fn has_position_info(&self) -> bool {
        self.has_scope() || !is_native_context_heap_object(self.context.deref().base)
    }

    pub unsafe fn start_position(&self) -> i32 {
        if self.has_scope() {
            return self.current_scope().start_position();
        }
        if is_native_context_heap_object(self.context.deref().base) {
            return 0;
        }
        self.context.closure_context().scope_info().start_position()
    }

    pub unsafe fn end_position(&self) -> i32 {
        if self.has_scope() {
            return self.current_scope().end_position();
        }
        if is_native_context_heap_object(self.context.deref().base) {
            return 0;
        }
        self.context.closure_context().scope_info().end_position()
    }

    /// Returns whether the current scope declares any variables.
    pub unsafe fn declares_locals(&self, mode: ScopeIteratorMode) -> bool {
        let type_ = self.type_();
        if matches!(type_, ScopeIteratorScopeType::ScopeTypeWith) {
            return matches!(mode, ScopeIteratorMode::ALL);
        }
        if matches!(type_, ScopeIteratorScopeType::ScopeTypeGlobal) {
            return matches!(mode, ScopeIteratorMode::ALL);
        }
        let mut declares_local = false;
        let visitor = DeclaresLocalsClosure { declares_local: declares_local.p() };
        {
            rt::object!(function_12, t = function_12::construct::<DeclaresLocalsClosure>(visitor));
            self.visit_scope(t, mode);
        }
        declares_local
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclaresLocalsClosure {
    pub declares_local: Ptr<bool>,
}

impl DeclaresLocalsClosure {
    #[inline]
    pub unsafe fn call(
        &self,
        name: DirectHandle<String>,
        value: DirectHandle<Object, Handle<Object>>,
        scope_type: ScopeIteratorScopeType,
    ) -> bool {
        *self.declares_local.m() = true;
        true
    }
}

impl ScopeIterator {
    /// Classifies the variables declared by the current scope.
    pub unsafe fn get_variable_info(&self, mode: ScopeIteratorMode) -> ScopeIteratorVariableInfo {
        let type_ = self.type_();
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
        let visitor = GetVariableInfoClosure { result: result.p() };
        {
            rt::object!(function_12, t = function_12::construct::<GetVariableInfoClosure>(visitor));
            self.visit_scope(t, mode);
        }
        result
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetVariableInfoClosure {
    pub result: Ptr<ScopeIteratorVariableInfo>,
}

impl GetVariableInfoClosure {
    #[inline]
    pub unsafe fn call(
        &self,
        name: DirectHandle<String>,
        value: DirectHandle<Object, Handle<Object>>,
        scope_type: ScopeIteratorScopeType,
    ) -> bool {
        // Keep in sync with scope_object(), which installs the "value unavailable"
        // accessor for these values.
        if is_optimized_out_object(value.deref_object()) || is_tdz_hole_object(value.deref_object()) {
            *self.result.m() = ScopeIteratorVariableInfo::AllUnavailable;
            return false;
        }
        *self.result.m() = ScopeIteratorVariableInfo::Available;
        true
    }
}

impl ScopeIterator {
    /// Returns whether the current scope should be ignored by debugger scope
    /// numbers.
    pub unsafe fn should_ignore(&self) -> bool {
        // Empty scopes are reported (e.g. so that they can be matched against
        // source maps), except for an empty script scope or eval scope. The latter
        // is also the root scope of wrapped functions and Function() functions.
        (matches!(self.type_(), ScopeIteratorScopeType::ScopeTypeScript)
            || (self.has_scope() && matches!(self.current_scope().scope_type(), ScopeType::EVAL_SCOPE)))
            && !self.declares_locals(ScopeIteratorMode::ALL)
    }

    /// Advances the iterator by the given scope number, skipping ignored scopes.
    /// Returns true if the scope was found, false otherwise.
    pub unsafe fn advance_to_scope_number(&self, mut scope_number: i32) -> bool {
        while !self.done() && self.should_ignore() {
            self.next();
        }
        while !self.done() && scope_number > 0 {
            scope_number -= 1;
            self.next();
            while !self.done() && self.should_ignore() {
                self.next();
            }
        }
        scope_number == 0 && !self.done()
    }

    pub unsafe fn in_paused_function_scopes(&self) -> bool {
        if self.function.base.is_null() || !self.has_scope() {
            return false;
        }
        // `function` is only reset after Next() has moved past the closure scope,
        // so explicitly check that the closure scope is (an ancestor of) the current
        // scope.
        let mut scope = optional_3::from_value(self.current_scope());
        while scope.base.has_value_2() {
            if scope.arrow_mut_2().scope_index() == self.closure_scope_index {
                return true;
            }
            scope = scope.arrow_mut_2().parent();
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
    pub unsafe fn context_belongs_to_current_script(&self) -> bool {
        if !self.has_scope() {
            return true;
        }
        let closure_created_in_own_context =
            self.current_scope().is_script_scope() || self.current_scope().is_module_scope();
        // 1. While we are still inside the scopes of the paused function,
        // *context == unwrap_evaluation_context(function->context()) indicates that
        // none of the paused function's own contexts have been pushed yet (e.g.
        // pausing in a function before context allocation). Top-level script and
        // module functions are the exception because they execute directly within
        // their own ScriptContext / ModuleContext.
        if self.in_paused_function_scopes() {
            if !closure_created_in_own_context
                && self.context.deref().base.base.eq(Self::unwrap_evaluation_context_with_context(
                    self.function.context(),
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
        if self.script.has_eval_from_scope_info() {
            let mut eval_caller = cast::<ScopeInfo, Object, _, Tagged<ScopeInfo>>(self.script.eval_from_scope_info());
            loop {
                if self.context.scope_info().base.base.eq(eval_caller.base.base) {
                    return false;
                }
                if !eval_caller.has_outer_scope_info() {
                    break;
                }
                eval_caller = eval_caller.outer_scope_info_2();
            }
        }
        // 3. For any other inner scope not in the paused function, reaching a
        // NativeContext, ScriptContext, or ModuleContext means all runtime contexts
        // allocated by the current script have been unwound, unless current_scope()
        // is itself the top-level script or module scope.
        if !closure_created_in_own_context
            && (is_native_context_heap_object(self.context.deref().base)
                || self.context.is_script_context()
                || self.context.is_module_context())
        {
            return false;
        }
        true
    }

    pub unsafe fn has_context(&self) -> bool {
        if self.has_scope() && self.needs_context() {
            // In rare cases we pause in a scope that doesn't have its context pushed
            // yet. E.g. when pausing in for-of loop headers (see
            // https://crbug.com/399002824).
            if !self.context_belongs_to_current_script() {
                return false;
            }
            // Otherwise, context belongs to the same script as current_scope() and
            // we can detect a not-yet-pushed context by comparing the scope ID of the
            // parsed scope and the runtime scope.
            if self.current_scope().unique_id_in_script() != self.context.scope_info().unique_id_in_script() {
                return false;
            }
        }
        !self.has_scope() || self.needs_context()
    }

    pub unsafe fn needs_context(&self) -> bool {
        let needs_context = self.current_scope().needs_context();
        // We try very hard to ensure that a function's context is already
        // available when we pause right at the beginning of that function.
        // This can be tricky when we pause via stack check or via
        // `BreakOnNextFunctionCall`, which happens normally in the middle of frame
        // construction and we have to "step into" the function first.
        //
        // We check this by ensuring that the current context is not the closure
        // context should the function need one. In that case the function has already
        // pushed the context and we are good.
        check_implies!(needs_context && self.current_scope_index == self.closure_scope_index && (self.current_scope().is_function_scope() || self.current_scope().is_eval_scope()) && !self.function.base.is_null(), Self::unwrap_evaluation_context_with_context(self.function.context()).base.base.ne(self.context.deref().base.base), c"needs_context && current_scope_index_ == closure_scope_index_ && (current_scope().is_function_scope() || current_scope().is_eval_scope()) && !function_.is_null() implies UnwrapEvaluationContext(function_->context()) != *context_");
        needs_context
    }

    pub unsafe fn advance_one_context(&self) {
        // DCHECK(!IsNativeContext(*context));
        // DCHECK(!context->previous().is_null());
        self.m().context = handle::<_, Handle_2<Context>>(self.context.previous(), self.isolate);
    }

    pub unsafe fn advance_scope(&self) {
        rt::dcheck!(self.has_scope());
        if self.needs_and_has_context() {
            // current_scope() needs a context so moving one scope up requires us to
            // also move up one context.
            self.advance_one_context();
        }
        let origin = self.current_scope();
        let mut parent = origin.parent();
        while parent.base.has_value_2() {
            self.m().current_scope_index = parent.arrow_mut_2().scope_index();
            if is_debugger_visible_parent(origin.p(), parent.deref_mut()) {
                return;
            }
            if self.needs_and_has_context() {
                self.advance_one_context();
            }
            parent = parent.arrow_mut_2().parent();
        }
        let outer = find_eval_outer_scope(self.isolate, DirectHandle::from_handle(self.script));
        if outer.to_bool_2() {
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
            self.m().function = Handle_2::<JSFunction>::new();
            self.m().script = handle::<_, Handle_2<Script>>(
                cast::<Script, HeapObject, _, Tagged<Script>>(self.script.eval_from_shared().script()),
                self.isolate,
            );
            self.m().debug_scope_info =
                handle::<_, Handle_2<DebugScriptScopeInfo>>(outer.arrow_mut_2().info().deref(), self.isolate);
            self.m().current_scope_index = outer.arrow_mut_2().scope_index();
        } else {
            // We left the root of the outermost scope tree we can reach (e.g. the
            // root of an indirect eval, a `new Function` or a wrapped function).
            // Continue with the runtime context chain.
            self.m().current_scope_index = -1;
        }
    }

    pub unsafe fn advance_context(&self) { self.advance_one_context(); }

    /// Move to the next scope.
    pub unsafe fn next(&self) {
        rt::dcheck!(!self.done());
        let scope_type = self.type_();
        if matches!(scope_type, ScopeIteratorScopeType::ScopeTypeGlobal) {
            // The global scope is always the last in the chain.
            // DCHECK(IsNativeContext(*context));
            self.m().context = Handle_2::<Context>::new();
            rt::dcheck!(self.done());
            return;
        }
        let leaving_closure = self.current_scope_index == self.closure_scope_index;
        if matches!(scope_type, ScopeIteratorScopeType::ScopeTypeScript) {
            rt::dcheck!(!self.has_scope() || self.current_scope().is_script_scope());
            self.m().seen_script_scope = true;
            if self.context.is_script_context() {
                self.m().context = handle::<_, Handle_2<Context>>(self.context.previous(), self.isolate);
            }
            self.m().current_scope_index = -1;
        } else if self.has_scope() {
            self.advance_scope();
        } else {
            self.advance_context();
        }
        self.unwrap_evaluation_context();
        // DCHECK_IMPLIES(has_scope() && needs_and_has_context(), current_scope().unique_id_in_script() ==
        //     context->scope_info()->unique_id_in_script());
        if leaving_closure {
            self.m().function = Handle_2::<JSFunction>::new();
        }
    }

    /// Return the type of the current scope.
    pub unsafe fn type_(&self) -> ScopeIteratorScopeType {
        rt::dcheck!(!self.done());
        if self.has_scope() {
            match self.current_scope().scope_type() {
                ScopeType::FUNCTION_SCOPE => {
                    return if self.in_inner_scope() {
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
                    return if self.in_inner_scope() {
                        ScopeIteratorScopeType::ScopeTypeEval
                    } else {
                        ScopeIteratorScopeType::ScopeTypeClosure
                    };
                }
                ScopeType::SHADOW_REALM_SCOPE => {
                    // DCHECK_IMPLIES(needs_and_has_context(), IsNativeContext(*context));
                    // TODO(v8:11989): New ScopeType for ShadowRealms?
                    return ScopeIteratorScopeType::ScopeTypeScript;
                }
            }
        }
        if is_native_context_heap_object(self.context.deref().base) {
            // DCHECK(is_js_global_object(context->global_object()));
            // If we are at the native context and have not yet seen script scope,
            // fake it.
            return if self.seen_script_scope {
                ScopeIteratorScopeType::ScopeTypeGlobal
            } else {
                ScopeIteratorScopeType::ScopeTypeScript
            };
        }
        if self.context.is_function_context()
            || self.context.is_eval_context()
            || self.context.is_debug_evaluate_context()
        {
            return ScopeIteratorScopeType::ScopeTypeClosure;
        }
        if self.context.is_catch_context() {
            return ScopeIteratorScopeType::ScopeTypeCatch;
        }
        if self.context.is_block_context() {
            return ScopeIteratorScopeType::ScopeTypeBlock;
        }
        if self.context.is_module_context() {
            return ScopeIteratorScopeType::ScopeTypeModule;
        }
        if self.context.is_script_context() {
            return ScopeIteratorScopeType::ScopeTypeScript;
        }
        // DCHECK(context->is_with_context());
        ScopeIteratorScopeType::ScopeTypeWith
    }

    /// Return the JavaScript object with the content of the current scope.
    pub unsafe fn scope_object(&self, mode: ScopeIteratorMode) -> Handle_2<JSObject> {
        rt::dcheck!(!self.done());
        let type_ = self.type_();
        if matches!(type_, ScopeIteratorScopeType::ScopeTypeGlobal) {
            rt::dcheck!(matches!(mode, ScopeIteratorMode::ALL));
            return Handle_2::from_handle(handle::<_, Handle_2<JSGlobalProxy>>(
                self.context.global_proxy(),
                self.isolate,
            ));
        }
        if matches!(type_, ScopeIteratorScopeType::ScopeTypeWith) {
            rt::dcheck!(matches!(mode, ScopeIteratorMode::ALL));
            rt::dcheck!(self.has_context());
            return self.with_context_extension();
        }
        let scope = self.isolate.factory().new_slow_js_object_with_null_proto();
        let visitor = ScopeObjectClosure { this_: self.p(), scope };
        {
            rt::object!(function_12, t = function_12::construct::<ScopeObjectClosure>(visitor));
            self.visit_scope(t, mode);
        }
        scope
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopeObjectClosure {
    pub this_: Ptr<ScopeIterator>,
    pub scope: Handle_2<JSObject>,
}

impl ScopeObjectClosure {
    #[inline]
    pub unsafe fn call(
        &self,
        name: DirectHandle<String>,
        value: DirectHandle<Object, Handle<Object>>,
        scope_type: ScopeIteratorScopeType,
    ) -> bool {
        rt::dcheck!(!is_the_hole_object(value.deref_object()));
        if is_optimized_out_object(value.deref_object()) {
            JSObject::set_accessor(
                DirectHandle::from_handle(self.scope),
                DirectHandle::from_direct_handle(name),
                DirectHandle::from_handle(self.this_.isolate.factory().value_unavailable_accessor()),
                NONE,
            )
            .check();
        } else if is_tdz_hole_object(value.deref_object()) {
            let is_overriden_repl_let = matches!(scope_type, ScopeIteratorScopeType::ScopeTypeScript)
                && JSReceiver::has_own_property_name(
                    self.this_.isolate,
                    DirectHandle::from_handle_js_object(self.scope),
                    DirectHandle::from_direct_handle(name),
                )
                .from_maybe(Ptr::to(&mut true));
            if !is_overriden_repl_let {
                // We also use the hole to represent overridden let-declarations via
                // REPL mode in a script context. Don't install the unavailable accessor
                // in that case.
                JSObject::set_accessor(
                    DirectHandle::from_handle(self.scope),
                    DirectHandle::from_direct_handle(name),
                    DirectHandle::from_handle(self.this_.isolate.factory().value_unavailable_accessor()),
                    NONE,
                )
                .check();
            }
        } else {
            // Overwrite properties. Sometimes names in the same scope can collide,
            // e.g. with extension objects introduced via local eval.
            JSReceiver::create_data_property(
                self.this_.isolate,
                DirectHandle::from_handle_js_object(self.scope),
                DirectHandle::from_direct_handle(name),
                value,
                just(ShouldThrow::DontThrow),
            )
            .check();
        }
        false
    }
}

impl ScopeIterator {
    /// Helper functions.
    pub unsafe fn visit_scope(&self, visitor: Ptr<function_12>, mode: ScopeIteratorMode) {
        match self.type_() {
            ScopeIteratorScopeType::ScopeTypeLocal
            | ScopeIteratorScopeType::ScopeTypeClosure
            | ScopeIteratorScopeType::ScopeTypeCatch
            | ScopeIteratorScopeType::ScopeTypeBlock
            | ScopeIteratorScopeType::ScopeTypeEval => {
                self.visit_local_scope(visitor, mode, self.type_());
            }
            ScopeIteratorScopeType::ScopeTypeModule => {
                if self.has_scope() {
                    self.visit_local_scope(visitor, mode, self.type_());
                    return;
                }
                rt::dcheck!(matches!(mode, ScopeIteratorMode::ALL));
                self.visit_module_scope(visitor);
            }
            ScopeIteratorScopeType::ScopeTypeScript => {
                rt::dcheck!(matches!(mode, ScopeIteratorMode::ALL));
                self.visit_script_scope(visitor);
            }
            ScopeIteratorScopeType::ScopeTypeWith | ScopeIteratorScopeType::ScopeTypeGlobal => {
                unreachable!();
            }
        }
    }

    /// Set variable value and return true on success.
    pub unsafe fn set_variable_value(
        &self,
        mut name: Handle_2<String>,
        value: DirectHandle<Object, Handle<Object>>,
    ) -> bool {
        rt::dcheck!(!self.done());
        name = self.isolate.factory().internalize_string_string(name);
        // Synthetic variables are compiler-introduced and not exposed to the user, so
        // they may carry values outside the JSAny type and must not be overwritten.
        if ScopeInfo::variable_is_synthetic(name.deref()) {
            return false;
        }
        match self.type_() {
            ScopeIteratorScopeType::ScopeTypeGlobal | ScopeIteratorScopeType::ScopeTypeWith => {}
            ScopeIteratorScopeType::ScopeTypeEval
            | ScopeIteratorScopeType::ScopeTypeBlock
            | ScopeIteratorScopeType::ScopeTypeCatch
            | ScopeIteratorScopeType::ScopeTypeModule => {
                if self.has_scope() {
                    if self.set_local_variable_value(DirectHandle::from_handle(name), value) {
                        return true;
                    }
                } else {
                    if matches!(self.type_(), ScopeIteratorScopeType::ScopeTypeModule)
                        && self.set_module_variable_value(DirectHandle::from_handle(name), value)
                    {
                        return true;
                    }
                    if self.set_context_variable_value(DirectHandle::from_handle(name), value) {
                        return true;
                    }
                }
                // The varblock scope of a sloppy function with non-simple parameters
                // can hold eval-introduced variables on its context extension object.
                // Mirror visit_local_scope, which lists them.
                if self.has_context() && self.context.scope_info().sloppy_eval_can_extend_vars() {
                    return self.set_context_extension_value(DirectHandle::from_handle(name), value);
                }
                return false;
            }
            ScopeIteratorScopeType::ScopeTypeLocal | ScopeIteratorScopeType::ScopeTypeClosure => {
                if self.has_scope() {
                    if self.set_local_variable_value(DirectHandle::from_handle(name), value) {
                        return true;
                    }
                    if !self.has_context() {
                        return false;
                    }
                } else if self.set_context_variable_value(DirectHandle::from_handle(name), value) {
                    return true;
                }
                // The above functions only set variables statically declared in the
                // function. There may be eval-introduced variables. Check them in
                // set_context_extension_value.
                return self.set_context_extension_value(DirectHandle::from_handle(name), value);
            }
            ScopeIteratorScopeType::ScopeTypeScript => {
                return self.set_script_variable_value(DirectHandle::from_handle(name), value);
            }
        }
        false
    }

    pub unsafe fn closure_scope_has_this_reference(&self) -> bool {
        // closure_scope_index can be -1 if parsing failed.
        self.closure_scope_index != -1
            && !self.closure_scope().has_this_declaration()
            && self.closure_scope().has_this_reference()
    }

    pub unsafe fn get_source_position(&self) -> i32 {
        if !self.frame_inspector.is_null() {
            self.frame_inspector.get_source_position()
        } else {
            rt::dcheck!(!self.generator.base.is_null());
            SharedFunctionInfo::ensure_source_positions_available(
                self.isolate,
                direct_handle_tagged(self.generator.function().shared(), self.isolate),
            );
            self.generator.source_position()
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
    pub unsafe fn is_local_in_tdz(&self, var: Ptr<DebugVariableInfo>, value: TaggedObject) -> bool {
        if is_the_hole_object(value) || is_tdz_hole_object(value) {
            return true;
        }
        // When hole initialization is elided (var.is_hole_initialization_elided),
        // the stack register holds `undefined` before the declaration runs instead
        // of an actual TdzHole. In that case we intentionally use the lightweight
        // static get_source_position() <= var.initializer_position heuristic rather
        // than scanning BytecodeArray and SourcePositionTable in the debugger. In
        // multi-binding destructuring declarations (`let [a, b = (debugger, 2)] =
        // [undefined]`), ParserBase::parse_variable_declarations assigns the end
        // position of the entire declaration as initializer_position for all
        // bindings in the pattern, so earlier bindings initialized to `undefined`
        // conservatively appear unavailable (<value unavailable>) on read-side
        // scope inspection while paused mid-declaration until the declaration
        // finishes. We consider this edge case working as intended.
        if var.is_hole_initialization_elided
            && is_undefined_object(value)
            && var.initializer_position != NO_SOURCE_POSITION
            && self.get_source_position() != NO_SOURCE_POSITION
            && self.get_source_position() <= var.initializer_position
        {
            return true;
        }
        false
    }

    pub unsafe fn visit_script_scope(&self, visitor: Ptr<function_12>) {
        let script_contexts = <DirectHandle<ScriptContextTable>>::with_object(
            self.context.native_context().script_context_table(),
            self.isolate,
        );
        // Skip the first script since that just declares 'this'.
        let len = *Ptr::to(&mut script_contexts.length(ACQUIRE_LOAD)).value_move();
        for i in 1..len {
            let context = <DirectHandle<Context>>::with_object(script_contexts.get(i), self.isolate);
            let scope_info = <DirectHandle<ScopeInfo>>::with_object(context.scope_info(), self.isolate);
            if self.visit_context_locals(visitor, scope_info, context, ScopeIteratorScopeType::ScopeTypeScript) {
                return;
            }
        }
    }

    pub unsafe fn visit_module_scope(&self, visitor: Ptr<function_12>) {
        // DCHECK(context->is_module_context());
        let scope_info = <DirectHandle<ScopeInfo>>::with_object(self.context.scope_info(), self.isolate);
        if self.visit_context_locals(
            visitor,
            scope_info,
            DirectHandle::from_handle(self.context),
            ScopeIteratorScopeType::ScopeTypeModule,
        ) {
            return;
        }
        let module_variable_count = scope_info.module_variable_count_2();
        let module = <DirectHandle<SourceTextModule>>::with_object(self.context.module(), self.isolate);
        for i in 0..module_variable_count {
            let mut index: i32 = 0;
            let mut raw_name = <Tagged<String>>::new();
            scope_info.module_variable(i, raw_name.p(), index.p(), Ptr::null(), Ptr::null(), Ptr::null(), Ptr::null());
            if ScopeInfo::variable_is_synthetic(raw_name) {
                continue;
            }
            let name = handle::<_, Handle_2<String>>(raw_name, self.isolate);
            let value = SourceTextModule::load_variable(self.isolate, module, index);
            if visitor.call(
                <DirectHandle<String>>::from_handle(name),
                DirectHandle::<Object, Handle<Object>>::from_handle(value),
                ScopeIteratorScopeType::ScopeTypeModule,
            ) {
                return;
            }
        }
    }

    pub unsafe fn visit_context_locals(
        &self,
        visitor: Ptr<function_12>,
        scope_info: DirectHandle<ScopeInfo>,
        context: DirectHandle<Context>,
        scope_type: ScopeIteratorScopeType,
    ) -> bool {
        // Fill all context locals to the context extension.
        let range = ScopeInfo::iterate_local_names(scope_info);
        let begin = range.begin();
        let end = range.end();
        while ne(begin, end) {
            'next: {
                let it = begin.deref();
                let name = Handle_2::with_object(it.name(), self.isolate);
                if ScopeInfo::variable_is_synthetic(name.deref()) {
                    break 'next;
                }
                let context_index = scope_info.context_header_length().wrapping_add(it.index());
                let value = indirect_handle_with_isolate(
                    Context::get_context(context, context_index, self.isolate),
                    self.isolate,
                );
                if visitor.call(
                    <DirectHandle<String>>::from_handle(name),
                    DirectHandle::<Object, Handle<Object>>::from_handle(value),
                    scope_type,
                ) {
                    return true;
                }
            }
            begin.inc();
        }
        false
    }

    pub unsafe fn visit_locals(
        &self,
        visitor: Ptr<function_12>,
        mode: ScopeIteratorMode,
        scope_type: ScopeIteratorScopeType,
    ) -> bool {
        if matches!(mode, ScopeIteratorMode::STACK) && self.current_scope().has_this_declaration() {
            rt::dcheck!(self.in_inner_scope());
            // TODO(bmeurer): We should refactor the general variable lookup
            // around "this", since the current way is rather hacky when the
            // receiver is context-allocated.
            let pair { first: this_alloc, second: this_index } = self.current_scope().receiver_info();
            let receiver: Handle<Object> = if matches!(this_alloc, VariableAllocationInfo::CONTEXT) {
                handle::<_, Handle<Object>>(self.context.get_no_cell(this_index), self.isolate)
            } else if self.frame_inspector.is_null() {
                Handle::<Object>::from_handle_js_any(handle(self.generator.receiver(), self.isolate))
            } else {
                self.frame_inspector.get_receiver()
            };
            if visitor.call(
                <DirectHandle<String>>::from_handle_internalized_string(self.isolate.factory().this_string()),
                DirectHandle::<Object, Handle<Object>>::from_handle(receiver),
                scope_type,
            ) {
                return true;
            }
        }
        if self.current_scope().has_function_variable() {
            let pair { first: fn_alloc, second: fn_index } = self.current_scope().function_variable_info();
            if !matches!(mode, ScopeIteratorMode::STACK) || !matches!(fn_alloc, VariableAllocationInfo::CONTEXT) {
                let name = <DirectHandle<String>>::with_object(
                    <Tagged<String>>::from_tagged(self.current_scope().function_variable_name()),
                    self.isolate,
                );
                let function_value: Handle<Object> = if self.in_inner_scope() {
                    Handle::<Object>::from_handle::<JSFunction>(if self.frame_inspector.is_null() {
                        self.function
                    } else {
                        self.frame_inspector.get_function()
                    })
                } else if matches!(fn_alloc, VariableAllocationInfo::CONTEXT) && self.has_context() {
                    check_lt!(
                        fn_index as u32,
                        self.context.length() as u32,
                        c"static_cast<unsigned>(fn_index) < static_cast<unsigned>(context_->length())"
                    );
                    indirect_handle_with_isolate(
                        Context::get_context(DirectHandle::from_handle(self.context), fn_index, self.isolate),
                        self.isolate,
                    )
                } else {
                    Handle::<Object>::from_handle(self.isolate.factory().optimized_out())
                };
                if visitor.call(name, DirectHandle::<Object, Handle<Object>>::from_handle(function_value), scope_type) {
                    return true;
                }
            }
        }
        let scope = self.current_scope();
        let pair { first: args_alloc, second: args_index } = scope.arguments_info();
        let mut i: i32 = 0;
        while i < scope.variable_count() {
            'next: {
                let var = scope.variable(i);
                // Create a handle for the name right away: computing the value below can
                // allocate (e.g. Context::Get boxing a double ContextCell), and the GC may
                // move the string.
                let name = <DirectHandle<InternalizedString>>::with_object(var.name, self.isolate);
                if var.is_synthetic {
                    // We want to materialize "new.target" for debug-evaluate.
                    if !matches!(mode, ScopeIteratorMode::STACK)
                        || !String::equals(
                            &name,
                            Tagged::from_tagged(self.isolate.factory().dot_new_target_string().deref()),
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
                        if !self.in_inner_scope() {
                            value = Handle::<Object>::from_handle(self.isolate.factory().optimized_out());
                        } else if self.frame_inspector.is_null() {
                            // Get the variable from the suspended generator.
                            rt::dcheck!(!self.generator.base.is_null());
                            let parameters_and_registers = self.generator.parameters_and_registers();
                            check_ge!(index, 0, c"index >= 0");
                            check_lt!(
                                index as u32,
                                *Ptr::to(&mut parameters_and_registers.ulength()).value_move(),
                                c"static_cast<uint32_t>(index) < parameters_and_registers->ulength().value()"
                            );
                            value =
                                handle::<_, Handle<Object>>(parameters_and_registers.get(index as u32), self.isolate);
                        } else if var.is_receiver {
                            value = self.frame_inspector.get_receiver();
                        } else {
                            let frame = self.get_frame();
                            if frame.is_unoptimized() {
                                check_ge!(index, 0, c"index >= 0");
                                let _cmp = (index as u32)
                                    < frame.get_actual_argument_count().max(frame.dyn_compute_parameters_count());
                                rt::check!(_cmp, v8_fatal, c"static_cast<uint32_t>(index) < std::max(frame->GetActualArgumentCount(), frame->ComputeParametersCount())");
                            }
                            value = self.frame_inspector.get_parameter(index);
                        }
                    }
                    VariableLocation::LOCAL => {
                        if !self.in_inner_scope() {
                            value = Handle::<Object>::from_handle(self.isolate.factory().optimized_out());
                        } else if self.frame_inspector.is_null() {
                            // Get the variable from the suspended generator.
                            rt::dcheck!(!self.generator.base.is_null());
                            let parameters_and_registers = self.generator.parameters_and_registers();
                            let parameter_count = self.function.shared().scope_info().parameter_count();
                            index = index.wrapping_add(parameter_count);
                            check_ge!(index, 0, c"index >= 0");
                            check_lt!(
                                index as u32,
                                *Ptr::to(&mut parameters_and_registers.ulength()).value_move(),
                                c"static_cast<uint32_t>(index) < parameters_and_registers->ulength().value()"
                            );
                            value =
                                handle::<_, Handle<Object>>(parameters_and_registers.get(index as u32), self.isolate);
                            if is_stale_register_object(value.deref_object()) {
                                // Optimized code doesn't store registers that are dead when it
                                // suspends the generator.
                                value = Handle::<Object>::from_handle(self.isolate.factory().optimized_out());
                            } else if self.is_local_in_tdz(var.p(), value.deref_object()) {
                                value = Handle::<Object>::from_handle(self.isolate.factory().tdz_hole_value());
                            }
                        } else {
                            let frame = self.get_frame();
                            if frame.is_unoptimized() {
                                check_ge!(index, 0, c"index >= 0");
                                check_lt!(
                                    index,
                                    frame.compute_expressions_count(),
                                    c"index < frame->ComputeExpressionsCount()"
                                );
                            }
                            value = self.frame_inspector.get_expression(index);
                            if is_stale_register_object(value.deref_object()) {
                                // The interpreter has resumed a generator that optimized code
                                // suspended, see above.
                                value = Handle::<Object>::from_handle(self.isolate.factory().optimized_out());
                            }
                            if is_optimized_out_object(value.deref_object()) {
                                // We'll rematerialize this later.
                                if matches!(args_alloc, VariableAllocationInfo::STACK) && args_index == var.index {
                                    break 'next;
                                }
                            } else if self.is_local_in_tdz(var.p(), value.deref_object()) {
                                // Variables that are `undefined` could also mean an elided hole
                                // write. We explicitly check the static scope information if we
                                // are currently stopped before the variable is actually initialized
                                // which means we are in the middle of that var's TDZ.
                                value = Handle::<Object>::from_handle(self.isolate.factory().tdz_hole_value());
                            }
                        }
                    }
                    VariableLocation::CONTEXT => 'switch: {
                        if matches!(mode, ScopeIteratorMode::STACK) {
                            break 'next;
                        }
                        if !self.has_context() {
                            // If the context was not yet pushed we report the variable as
                            // unavailable.
                            value = Handle::<Object>::from_handle(self.isolate.factory().tdz_hole_value());
                            break 'switch;
                        }
                        // DCHECK_EQ(context->scope_info()->context_slot_index(*name), index);
                        // Context::get() only DCHECKs the index. Make sure a context that is
                        // out of sync with the parsed scope can't cause an out-of-bounds read.
                        check_lt!(
                            index as u32,
                            self.context.length() as u32,
                            c"static_cast<unsigned>(index) < static_cast<unsigned>(context_->length())"
                        );
                        value = indirect_handle_with_isolate(
                            Context::get_context(DirectHandle::from_handle(self.context), index, self.isolate),
                            self.isolate,
                        );
                    }
                    VariableLocation::MODULE => {
                        if matches!(mode, ScopeIteratorMode::STACK) {
                            break 'next;
                        }
                        // if (var->is_export()) continue;
                        let module = <DirectHandle<SourceTextModule>>::with_object(self.context.module(), self.isolate);
                        value = SourceTextModule::load_variable(self.isolate, module, var.index);
                    }
                }
                if visitor.call(
                    <DirectHandle<String>>::from_direct_handle_internalized_string(name),
                    DirectHandle::<Object, Handle<Object>>::from_handle(value),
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
    pub unsafe fn with_context_extension(&self) -> Handle_2<JSObject> {
        check!(self.context.is_with_context(), c"context_->IsWithContext()");
        if !is_js_object_heap_object(self.context.extension_receiver().base) {
            // DCHECK(is_js_proxy(context->extension_receiver()) || is_wasm_object(context->extension_receiver()));
            return self.isolate.factory().new_slow_js_object_with_null_proto();
        }
        handle(cast::<JSObject, JSReceiver, _, Tagged<JSObject>>(self.context.extension_receiver()), self.isolate)
    }

    /// Create a plain JSObject which materializes the block scope for the specified
    /// block context.
    pub unsafe fn visit_local_scope(
        &self,
        visitor: Ptr<function_12>,
        mode: ScopeIteratorMode,
        scope_type: ScopeIteratorScopeType,
    ) {
        if self.has_scope() {
            if self.visit_locals(visitor, mode, scope_type) {
                return;
            }
            if matches!(mode, ScopeIteratorMode::STACK)
                && matches!(self.type_(), ScopeIteratorScopeType::ScopeTypeLocal)
            {
                // Hide |this| in arrow functions that may be embedded in other functions
                // but don't force |this| to be context-allocated. Otherwise we'd find the
                // wrong |this| value.
                if !self.closure_scope().has_this_declaration() && !self.closure_scope().has_this_reference() {
                    if visitor.call(
                        <DirectHandle<String>>::from_handle_internalized_string(self.isolate.factory().this_string()),
                        DirectHandle::<Object, Handle<Object>>::from_handle_undefined(
                            self.isolate.factory().undefined_value(),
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
                // function_get_arguments does.
                if !self.frame_inspector.is_null() && !self.closure_scope().is_arrow_scope() {
                    let pair { first: args_alloc, second: args_index } = self.closure_scope().arguments_info();
                    let mut arguments_optimized_out = false;
                    if matches!(args_alloc, VariableAllocationInfo::NONE) {
                        let mut i: i32 = 0;
                        while i < self.closure_scope().variable_count() {
                            let var = self.closure_scope().variable(i);
                            if var.name.base.base.eq(self.isolate.factory().arguments_string_2().deref().base.base) {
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
                    let frame = self.get_frame();
                    if !arguments_optimized_out && matches!(args_alloc, VariableAllocationInfo::STACK) {
                        if frame.is_unoptimized() {
                            check_ge!(args_index, 0, c"args_index >= 0");
                            check_lt!(
                                args_index,
                                frame.compute_expressions_count(),
                                c"args_index < frame->ComputeExpressionsCount()"
                            );
                        }
                        arguments_optimized_out =
                            is_optimized_out_object(self.frame_inspector.get_expression(args_index).deref_object());
                    }
                    if arguments_optimized_out {
                        let arguments =
                            Accessors::function_get_arguments(frame, self.frame_inspector.inlined_frame_index());
                        if visitor.call(
                            <DirectHandle<String>>::from_handle_internalized_string(
                                self.isolate.factory().arguments_string_2(),
                            ),
                            DirectHandle::<Object, Handle<Object>>::from_handle_js_object(arguments),
                            scope_type,
                        ) {
                            return;
                        }
                    }
                }
            }
        } else {
            rt::dcheck!(matches!(mode, ScopeIteratorMode::ALL));
            let scope_info = <DirectHandle<ScopeInfo>>::with_object(self.context.scope_info(), self.isolate);
            if self.visit_context_locals(visitor, scope_info, DirectHandle::from_handle(self.context), scope_type) {
                return;
            }
        }
        if matches!(mode, ScopeIteratorMode::ALL) && self.has_context() {
            // DCHECK(!context->is_script_context());
            // DCHECK(!IsNativeContext(*context));
            // DCHECK(!context->is_with_context());
            if !self.context.scope_info().sloppy_eval_can_extend_vars() {
                return;
            }
            if self.context.extension_object().base.is_null() {
                return;
            }
            let extension = <DirectHandle<JSObject>>::with_object(self.context.extension_object(), self.isolate);
            let keys = <DirectHandle<FixedArray>>::from_handle(
                KeyAccumulator::get_keys_isolate(
                    self.isolate,
                    DirectHandle::from_direct_handle_js_object(extension),
                    KeyCollectionMode::OwnOnly,
                    ENUMERABLE_STRINGS,
                    GetKeysConversion::ConvertToString,
                    false,
                    true,
                )
                .to_handle_checked(),
            );
            let keys_len = *Ptr::to(&mut keys.ulength()).value_move();
            for i in 0..keys_len {
                // Names of variables introduced by eval are strings.
                rt::dcheck!(is_string(<TaggedArrayBase<FixedArray, Object>>::get(&keys, i)));
                let key = Handle_2::with_object(cast::<String, Object, _, Tagged<String>>(keys.get(i)), self.isolate);
                let value = JSReceiver::get_data_property_isolate(
                    self.isolate,
                    DirectHandle::from_direct_handle_js_object(extension),
                    DirectHandle::from_handle_string(key),
                    AllowAllocation::new(true),
                );
                if visitor.call(
                    <DirectHandle<String>>::from_handle(key),
                    DirectHandle::<Object, Handle<Object>>::from_handle(value),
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
        &self,
        variable_name: DirectHandle<String>,
        new_value: DirectHandle<Object, Handle<Object>>,
    ) -> bool {
        let internalized_name =
            checked_cast_tagged::<InternalizedString, _, Tagged<InternalizedString>, CastTraitsInternalizedString, _>(
                variable_name.deref(),
            );
        let scope = self.current_scope();
        let mut i: i32 = 0;
        while i < scope.variable_count() {
            let var = scope.variable(i);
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
                        if !self.in_inner_scope() || var.is_receiver {
                            return false;
                        }
                        rt::dcheck!(matches!(var.mode, VariableMode::Var));
                        if self.frame_inspector.is_null() {
                            // Set the variable in the suspended generator.
                            rt::dcheck!(!self.generator.base.is_null());
                            let parameters_and_registers = <DirectHandle<FixedArray>>::with_object(
                                self.generator.parameters_and_registers(),
                                self.isolate,
                            );
                            check_ge!(index, 0, c"index >= 0");
                            check_lt!(
                                index as u32,
                                *Ptr::to(&mut parameters_and_registers.ulength()).value_move(),
                                c"static_cast<uint32_t>(index) < parameters_and_registers->ulength().value()"
                            );
                            parameters_and_registers.set_value(index as u32, new_value.deref_object(), DEFAULT_MODE);
                        } else {
                            let frame = self.get_frame();
                            if !frame.is_unoptimized() {
                                return false;
                            }
                            frame.set_parameter_value(index, new_value.deref_object());
                        }
                        return true;
                    }
                    VariableLocation::LOCAL => {
                        if !self.in_inner_scope() {
                            return false;
                        }
                        if self.frame_inspector.is_null() {
                            // Set the variable in the suspended generator.
                            rt::dcheck!(!self.generator.base.is_null());
                            let parameter_count = self.function.shared().scope_info().parameter_count();
                            index = index.wrapping_add(parameter_count);
                            let parameters_and_registers = <DirectHandle<FixedArray>>::with_object(
                                self.generator.parameters_and_registers(),
                                self.isolate,
                            );
                            check_ge!(index, 0, c"index >= 0");
                            check_lt!(
                                index as u32,
                                *Ptr::to(&mut parameters_and_registers.ulength()).value_move(),
                                c"static_cast<uint32_t>(index) < parameters_and_registers->ulength().value()"
                            );
                            let current_val = parameters_and_registers.get(index as u32);
                            // Intentional: set_local_variable_value intentionally checks only
                            // actual hole values (is_the_hole / is_tdz_hole) and does not call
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
                            parameters_and_registers.set_value(index as u32, new_value.deref_object(), DEFAULT_MODE);
                        } else {
                            // Set the variable on the stack.
                            let frame = self.get_frame();
                            if !frame.is_unoptimized() {
                                return false;
                            }
                            check_ge!(index, 0, c"index >= 0");
                            check_lt!(
                                index,
                                frame.compute_expressions_count(),
                                c"index < frame->ComputeExpressionsCount()"
                            );
                            let current_val = DirectHandle::<Object, Handle<Object>>::from_handle(
                                self.frame_inspector.get_expression(index),
                            );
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
                            frame.set_expression(index, new_value.deref_object());
                        }
                        return true;
                    }
                    VariableLocation::CONTEXT => {
                        if !self.has_context() {
                            return false;
                        }
                        // We know of at least one open bug where the context and scope chain
                        // don't match (https://crbug.com/753338).
                        // Skip the write if the context's ScopeInfo doesn't know anything
                        // about this variable.
                        let mut lookup_result = rt::room!(VariableLookupResult);
                        if self
                            .context
                            .scope_info()
                            .context_slot_index_with_lookup_result(variable_name.deref(), lookup_result.p())
                            != index
                        {
                            return false;
                        }
                        check_lt!(
                            index as u32,
                            self.context.length() as u32,
                            c"static_cast<unsigned>(index) < static_cast<unsigned>(context_->length())"
                        );
                        if self.context.is_element_tdz_hole(index) {
                            return false;
                        }
                        Context::set_context(DirectHandle::from_handle(self.context), index, new_value, self.isolate);
                        if matches!(lookup_result.maybe_assigned_flag, MaybeAssignedFlag::NotAssigned) {
                            // Mutating a NotAssigned context slot via the debugger invalidates
                            // compiler assumptions that NotAssigned slots are immutable.
                            self.isolate.mark_context_slot_not_assigned_is_unreliable();
                        }
                        return true;
                    }
                    VariableLocation::MODULE => {
                        if !self.has_context() || !var.is_export() {
                            return false;
                        }
                        let module = <DirectHandle<SourceTextModule>>::with_object(self.context.module(), self.isolate);
                        let current_val = module.get_cell(var.index).value();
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
        &self,
        variable_name: DirectHandle<String>,
        new_value: DirectHandle<Object, Handle<Object>>,
    ) -> bool {
        if !self.context.has_extension() {
            return false;
        }
        // DCHECK(is_js_context_extension_object(context->extension_object()));
        let ext = <DirectHandle<JSObject>>::with_object(self.context.extension_object(), self.isolate);
        rt::local!(
            it = LookupIterator::construct(
                self.isolate,
                DirectHandle::from_direct_handle_js_object(ext),
                DirectHandle::from_direct_handle(variable_name),
                LookupIteratorConfiguration::OWN
            )
        );
        let maybe = JSReceiver::has_property(it);
        // DCHECK(maybe.is_just());
        if !maybe.from_just() {
            return false;
        }
        check!(
            Object::set_data_property(it, new_value).to_checked(),
            c"Object::SetDataProperty(&it, new_value).ToChecked()"
        );
        true
    }

    pub unsafe fn set_context_variable_value(
        &self,
        variable_name: DirectHandle<String>,
        new_value: DirectHandle<Object, Handle<Object>>,
    ) -> bool {
        let mut lookup_result = rt::room!(VariableLookupResult);
        let slot_index =
            self.context.scope_info().context_slot_index_with_lookup_result(variable_name.deref(), lookup_result.p());
        if slot_index < 0 {
            return false;
        }
        check_lt!(
            slot_index as u32,
            self.context.length() as u32,
            c"static_cast<unsigned>(slot_index) < static_cast<unsigned>(context_->length())"
        );
        if self.context.is_element_tdz_hole(slot_index) {
            return false;
        }
        Context::set_context(DirectHandle::from_handle(self.context), slot_index, new_value, self.isolate);
        if matches!(lookup_result.maybe_assigned_flag, MaybeAssignedFlag::NotAssigned) {
            // Mutating a NotAssigned context slot via the debugger invalidates
            // compiler assumptions that NotAssigned slots are immutable.
            self.isolate.mark_context_slot_not_assigned_is_unreliable();
        }
        true
    }

    pub unsafe fn set_module_variable_value(
        &self,
        variable_name: DirectHandle<String>,
        new_value: DirectHandle<Object, Handle<Object>>,
    ) -> bool {
        let mut mode = VariableMode::Let;
        let mut init_flag = InitializationFlag::NeedsInitialization;
        let mut maybe_assigned_flag = MaybeAssignedFlag::NotAssigned;
        let cell_index = self.context.scope_info().module_index(
            variable_name.deref(),
            mode.p(),
            init_flag.p(),
            maybe_assigned_flag.p(),
            Ptr::null(),
        );
        // Setting imports is currently not supported.
        if !matches!(SourceTextModuleDescriptor::get_cell_index_kind(cell_index), CellIndexKind::Export) {
            return false;
        }
        let module = <DirectHandle<SourceTextModule>>::with_object(self.context.module(), self.isolate);
        let current_val = module.get_cell(cell_index).value();
        if is_the_hole_object(current_val) || is_tdz_hole_object(current_val) {
            return false;
        }
        SourceTextModule::store_variable(module, cell_index, new_value);
        true
    }

    pub unsafe fn set_script_variable_value(
        &self,
        variable_name: DirectHandle<String>,
        new_value: DirectHandle<Object, Handle<Object>>,
    ) -> bool {
        let script_contexts = <DirectHandle<ScriptContextTable>>::with_object(
            self.context.native_context().script_context_table(),
            self.isolate,
        );
        let mut lookup_result = rt::room!(VariableLookupResult);
        if script_contexts.lookup(variable_name, lookup_result.p()) {
            let script_context =
                <DirectHandle<Context>>::with_object(script_contexts.get(lookup_result.context_index), self.isolate);
            check_lt!(
                lookup_result.slot_index as u32,
                script_context.length() as u32,
                c"static_cast<unsigned>(lookup_result.slot_index) < static_cast<unsigned>(script_context->length())"
            );
            if script_context.is_element_tdz_hole(lookup_result.slot_index) {
                return false;
            }
            Context::set_context(script_context, lookup_result.slot_index, new_value, self.isolate);
            if matches!(lookup_result.maybe_assigned_flag, MaybeAssignedFlag::NotAssigned) {
                // Mutating a NotAssigned context slot via the debugger invalidates
                // compiler assumptions that NotAssigned slots are immutable.
                self.isolate.mark_context_slot_not_assigned_is_unreliable();
            }
            return true;
        }
        false
    }
}
