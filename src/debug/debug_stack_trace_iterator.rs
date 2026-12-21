// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/debug/debug-stack-trace-iterator.cc, src/debug/debug-stack-trace-iterator.h

use std::ptr;
use crate::include::v8_isolate;
use crate::include::v8_function::Function;
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_primitive::String;
use crate::include::v8_value::Value;
use crate::lib::memory::{default_delete, unique_ptr};
use crate::lib::vector::VectorSharedFunctionInfoHandle;
use crate::src::api::api::{Utils, to_api_handle};
use crate::src::base::logging::{check, check_not_null};
use crate::src::base::strong_alias::AllowAllocation;
use crate::src::copies::lib::memory::make_unique_debug_scope_iterator;
use crate::src::debug::debug_scopes;
use crate::src::debug::debug_evaluate::DebugEvaluate;
use crate::src::debug::debug_frames::FrameInspector;
use crate::src::debug::debug_interface::{ScopeIterator, Script, StackTraceIterator};
use crate::src::debug::debug_wasm_objects::get_wasm_scope_iterator;
use crate::src::debug::interface_types::Location;
use crate::src::execution::frames::{
    DebuggableStackFrameIterator, FrameSummaries, FrameSummary, JavaScriptFrame, StackFrame, WasmFrame,
};
use crate::src::execution::interrupts_scope::SafeForInterruptsScope;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::stack_guard::StackGuard;
use crate::src::handles::handles::{DirectHandle, Handle, Handle_2, handle};
use crate::src::objects::script;
use crate::src::objects::casting::cast;
use crate::src::objects::contexts::Context;
use crate::src::objects::function_kind::{FunctionKind, is_resumable_function};
use crate::src::objects::heap_object::{is_context, is_script};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::object_predicates::is_smi_object;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball_predicates::is_tdz_hole_object;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::Tagged;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugStackTraceIterator {
    pub base: StackTraceIterator,
    pub isolate: Ptr<Isolate>,
    pub iterator: DebuggableStackFrameIterator,
    pub frame_inspector: unique_ptr<FrameInspector, default_delete<FrameInspector>>,
    pub inlined_frame_index: i32,
    pub is_top_frame: bool,
    pub resumable_fn_on_stack: bool,
}

rt::derives!(DebugStackTraceIterator, base: StackTraceIterator);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugStackTraceIteratorVtable {
    pub destroy: unsafe fn(*mut DebugStackTraceIterator),
    pub delete: unsafe fn(*mut DebugStackTraceIterator),
    pub done: unsafe fn(*const DebugStackTraceIterator) -> bool,
    pub advance: unsafe fn(*mut DebugStackTraceIterator),
    pub get_context_id: unsafe fn(*const DebugStackTraceIterator) -> i32,
    pub get_receiver: unsafe fn(*const DebugStackTraceIterator) -> MaybeLocal<Value>,
    pub get_return_value: unsafe fn(*const DebugStackTraceIterator) -> Local<Value>,
    pub get_function_debug_name: unsafe fn(*const DebugStackTraceIterator) -> Local<String>,
    pub get_script: unsafe fn(*const DebugStackTraceIterator) -> Local<Script>,
    pub get_source_location: unsafe fn(*const DebugStackTraceIterator) -> Location,
    pub get_function_location: unsafe fn(*const DebugStackTraceIterator) -> Location,
    pub get_function: unsafe fn(*const DebugStackTraceIterator) -> Local<Function>,
    pub get_scope_iterator:
        unsafe fn(*const DebugStackTraceIterator) -> unique_ptr<ScopeIterator, default_delete<ScopeIterator>>,
    pub can_be_restarted: unsafe fn(*const DebugStackTraceIterator) -> bool,
    pub evaluate: unsafe fn(*mut DebugStackTraceIterator, usize, bool, i32) -> MaybeLocal<Value>,
}

impl rt::Destroy for DebugStackTraceIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut DebugStackTraceIterator) { DebugStackTraceIterator::destroy(&*this) }
}

pub static DEBUG_STACK_TRACE_ITERATOR_VTABLE: rt::Const<(rt::VTable<DebugStackTraceIteratorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DebugStackTraceIteratorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            done: |p0| unsafe { (*p0).done() },
            advance: |p0| unsafe { (*p0).advance() },
            get_context_id: |p0| unsafe { (*p0).get_context_id() },
            get_receiver: |p0| unsafe { (*p0).get_receiver() },
            get_return_value: |p0| unsafe { (*p0).get_return_value() },
            get_function_debug_name: |p0| unsafe { (*p0).get_function_debug_name() },
            get_script: |p0| unsafe { (*p0).get_script() },
            get_source_location: |p0| unsafe { (*p0).get_source_location() },
            get_function_location: |p0| unsafe { (*p0).get_function_location() },
            get_function: |p0| unsafe { (*p0).get_function() },
            get_scope_iterator: |p0| unsafe { (*p0).get_scope_iterator() },
            can_be_restarted: |p0| unsafe { (*p0).can_be_restarted() },
            evaluate: |p0, p1, p2, p3| unsafe { (*p0).evaluate(rt::same_bytes(p1), p2, p3) },
        },
    },));

impl StackTraceIterator {
    pub unsafe fn create(isolate: Ptr<v8_isolate::Isolate>, index: i32) -> unique_ptr<Self, default_delete<Self>> {
        let p = rt::operator_new(size_of::<DebugStackTraceIterator>()).cast::<DebugStackTraceIterator>();
        p.construct(isolate.cast(), index);
        unique_ptr::with_ptr(p.cast())
    }
}

impl DebugStackTraceIterator {
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, mut index: i32) {
        *self.p().cast::<StackTraceIterator>().m() = StackTraceIterator::new();
        self.m().vptr = Ptr::new(rt::table!(DEBUG_STACK_TRACE_ITERATOR_VTABLE));
        self.m().isolate = isolate;
        self.iterator.construct_with_id(isolate, isolate.debug().break_frame_id());
        self.m().frame_inspector = unique_ptr::<FrameInspector, default_delete<FrameInspector>>::new();
        self.m().is_top_frame = true;
        self.m().resumable_fn_on_stack = false;
        if self.iterator.done() {
            return;
        }
        self.update_inline_frame_index_and_resumable_fn_on_stack();
        self.advance();
        while !self.done() && index > 0 {
            self.advance();
            index -= 1;
        }
    }

    pub unsafe fn destroy(&self) {
        self.frame_inspector.destroy::<(), (), (), ()>();
        StackTraceIterator::destroy(self);
    }

    pub unsafe fn done(&self) -> bool { self.iterator.done() }

    pub unsafe fn advance(&self) {
        loop {
            self.m().inlined_frame_index = self.inlined_frame_index.wrapping_sub(1);
            while self.inlined_frame_index >= 0 {
                // Omit functions from native and extension scripts.
                if {
                    rt::object!(t = FrameSummary::get(self.iterator.frame(), self.inlined_frame_index));
                    t.is_subject_to_debugging()
                } {
                    break;
                }
                self.m().is_top_frame = false;
                self.m().inlined_frame_index = self.inlined_frame_index.wrapping_sub(1);
            }
            if self.inlined_frame_index >= 0 {
                self.frame_inspector.reset::<(), (), (), ()>({
                    let p = rt::operator_new(size_of::<FrameInspector>()).cast::<FrameInspector>();
                    p.construct(self.iterator.frame(), self.inlined_frame_index, self.isolate);
                    p
                });
                break;
            }
            self.m().is_top_frame = false;
            self.frame_inspector.reset::<(), (), (), ()>(Ptr::null());
            self.iterator.advance();
            if self.iterator.done() {
                break;
            }
            self.update_inline_frame_index_and_resumable_fn_on_stack();
        }
    }

    pub unsafe fn get_context_id(&self) -> i32 {
        rt::dcheck!(!self.done());
        let context = DirectHandle::<Object, Handle<Object>>::from_handle(self.frame_inspector.get_context());
        if is_context(context.deref_object()) {
            let value = cast::<Context, Object, _, Tagged<Context>>(context.deref_object())
                .native_context()
                .debug_context_id()
                .base;
            if is_smi_object(value) {
                return Smi::to_int(value);
            }
        }
        0
    }

    pub unsafe fn get_receiver(&self) -> MaybeLocal<Value> {
        rt::dcheck!(!self.done());
        if self.frame_inspector.is_java_script()
            && matches!(self.frame_inspector.get_function().shared().kind(), FunctionKind::ArrowFunction)
        {
            // FrameInspector is not able to get receiver for arrow function.
            // So let's try to fetch it using same logic as is used to retrieve 'this'
            // during DebugEvaluate::Local.
            let function = <DirectHandle<JSFunction>>::from_handle(self.frame_inspector.get_function());
            let context = <DirectHandle<Context>>::with_object(function.context(), self.isolate);
            // Arrow function defined in top level function without references to
            // variables may have NativeContext as context.
            if !context.is_function_context() {
                return MaybeLocal::new();
            }
            rt::object!(
                scope_iterator = debug_scopes::ScopeIterator::construct(self.isolate, self.frame_inspector.get())
            );
            // We lookup this variable in function context only when it is used in arrow
            // function otherwise V8 can optimize it out.
            if !scope_iterator.closure_scope_has_this_reference() {
                return MaybeLocal::new();
            }
            let slot_index = context
                .scope_info()
                .context_slot_index(Tagged::from_tagged(self.isolate.factory().this_string().deref()));
            if slot_index < 0 {
                return MaybeLocal::new();
            }
            let value = DirectHandle::<Object, Handle<Object>>::with_object_object(
                context.get_no_cell(slot_index),
                self.isolate,
            );
            if is_tdz_hole_object(value.deref_object()) {
                return MaybeLocal::new();
            }
            return MaybeLocal::from_local(Utils::to_local_object(value));
        }
        let value = DirectHandle::<Object, Handle<Object>>::from_handle(self.frame_inspector.get_receiver());
        // DCHECK(value.is_null() || !is_the_hole(*value));
        if value.is_null() || (is_smi_object(value.deref_object()) || !is_tdz_hole_object(value.deref_object())) {
            return MaybeLocal::from_local(Utils::to_local_object(value));
        }
        MaybeLocal::new()
    }

    pub unsafe fn get_return_value(&self) -> Local<Value> {
        check!(!self.done(), c"!Done()");
        if self.frame_inspector.to_bool() && self.frame_inspector.is_wasm() {
            return Local::new();
        }
        check_not_null!(self.iterator.frame(), c"(iterator_.frame()) != nullptr");
        let is_optimized = self.iterator.frame().is_optimized_js();
        if is_optimized
            || !self.is_top_frame
            || !self.isolate.debug().is_break_at_return(self.iterator.javascript_frame())
        {
            return Local::new();
        }
        Utils::to_local::<Object, _, Value>(self.isolate.debug().return_value_handle())
    }

    // DCHECK(!done());
    pub unsafe fn get_function_debug_name(&self) -> Local<String> {
        Utils::to_local_string(self.frame_inspector.get_function_name())
    }

    pub unsafe fn get_script(&self) -> Local<Script> {
        rt::dcheck!(!self.done());
        let value = DirectHandle::<Object, Handle<Object>>::from_handle_script(self.frame_inspector.get_script());
        if !is_script(value.deref_object()) {
            return Local::new();
        }
        to_api_handle(DirectHandle::from_direct_handle_script(cast::<script::Script, Object, _, _>(value)))
    }

    pub unsafe fn get_source_location(&self) -> Location {
        rt::dcheck!(!self.done());
        let script = self.get_script();
        if script.base.is_empty() {
            rt::local!(v = Location::construct());
            return *v;
        }
        script.get_source_location(self.frame_inspector.get_source_position())
    }

    pub unsafe fn get_function_location(&self) -> Location {
        rt::dcheck!(!self.done());
        let func = self.get_function();
        if !func.base.is_empty() {
            rt::local!(
                v = Location::construct_with_line_number(
                    func.get_script_line_number(),
                    func.get_script_column_number()
                )
            );
            return *v;
        }
        if self.iterator.frame().is_wasm() {
            let frame = WasmFrame::cast(self.iterator.frame().cast());
            let module = frame.dyn_trusted_instance_data().module();
            let func_index: u32 = {
                rt::object!(t = FrameSummary::get(frame.cast(), self.inlined_frame_index));
                t.as_wasm().function_index()
            };
            let offset = module.functions.index(func_index as usize).code.offset();
            rt::local!(v = Location::construct_with_line_number(0, offset as i32));
            return *v;
        }
        rt::local!(v = Location::construct());
        *v
    }

    pub unsafe fn get_function(&self) -> Local<Function> {
        rt::dcheck!(!self.done());
        if !self.frame_inspector.is_java_script() {
            return Local::new();
        }
        Utils::to_local::<JSFunction, _, Function>(self.frame_inspector.get_function())
    }

    pub unsafe fn get_shared_function_info(&self) -> Handle_2<SharedFunctionInfo> {
        rt::dcheck!(!self.done());
        if !self.frame_inspector.is_java_script() {
            return Handle_2::new();
        }
        handle(self.frame_inspector.get_function().shared(), self.isolate)
    }

    pub unsafe fn get_scope_iterator(&self) -> unique_ptr<ScopeIterator, default_delete<ScopeIterator>> {
        rt::dcheck!(!self.done());
        if self.iterator.frame().is_wasm() {
            return get_wasm_scope_iterator(WasmFrame::cast(self.iterator.frame().cast()));
        }
        unique_ptr::<ScopeIterator, default_delete<ScopeIterator>>::from_unique_ptr(Ptr::to(
            &mut rt::scoped(make_unique_debug_scope_iterator(self.isolate, self.frame_inspector.get())).0,
        ))
    }

    pub unsafe fn can_be_restarted(&self) -> bool {
        rt::dcheck!(!self.done());
        if self.resumable_fn_on_stack {
            return false;
        }
        let frame = self.iterator.frame().cast::<StackFrame>();
        // We do not support restarting WASM frames.

        if frame.is_wasm() {
            return false;
        }
        // Check that no embedder API calls are between the top-most frame, and the
        // current frame. While we *could* determine whether embedder
        // frames are safe to terminate (via the CallDepthScope chain), we don't know
        // if embedder frames would cancel the termination effectively breaking
        // restart frame.
        if self.isolate.thread_local_top_mut().last_api_entry < frame.fp() {
            return false;
        }
        true
    }

    pub unsafe fn update_inline_frame_index_and_resumable_fn_on_stack(&self) {
        check!(!self.iterator.done(), c"!iterator_.done()");
        rt::local!(summaries, FrameSummaries);
        self.iterator.frame().dyn_summarize(summaries, AllowAllocation::new(true));
        let _summaries = rt::guard(summaries);
        self.m().inlined_frame_index = summaries.size();
        if self.resumable_fn_on_stack {
            return;
        }
        let frame = self.iterator.frame().cast::<StackFrame>();
        if !frame.is_javascript() {
            return;
        }
        rt::scoped!(VectorSharedFunctionInfoHandle, shareds = VectorSharedFunctionInfoHandle::new());
        JavaScriptFrame::cast(frame).get_functions_handle(shareds.p());
        for shared in rt::each(shareds.begin_mut().__i, shareds.end_mut().__i) {
            if is_resumable_function(shared.kind()) {
                self.m().resumable_fn_on_stack = true;
                return;
            }
        }
    }

    pub unsafe fn evaluate(
        &self,
        source: Local<String>,
        throw_on_side_effect: bool,
        scope_index: i32,
    ) -> MaybeLocal<Value> {
        rt::dcheck!(!self.done());
        let mut value = DirectHandle::<Object, Handle<Object>>::new();
        rt::object!(
            safe_for_interrupt_scope = SafeForInterruptsScope::construct(self.isolate, StackGuard::ALL_INTERRUPTS)
        );
        if !DebugEvaluate::local(
            self.isolate,
            self.iterator.frame().id(),
            self.inlined_frame_index,
            Utils::open_direct_handle_string(source.deref()),
            throw_on_side_effect,
            scope_index,
        )
        .to_handle_direct_handle_ptr(value.p())
        {
            return MaybeLocal::new();
        }
        MaybeLocal::from_local(Utils::to_local_object(value))
    }

    pub unsafe fn prepare_restart(&self) {
        check!(!self.done(), c"!Done()");
        check!(self.can_be_restarted(), c"CanBeRestarted()");
        self.isolate.debug().prepare_restart_frame(self.iterator.javascript_frame(), self.inlined_frame_index);
    }
}
