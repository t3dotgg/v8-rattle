// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/debug/debug-stack-trace-iterator.cc, src/debug/debug-stack-trace-iterator.h

use crate::include::v8_isolate;
use crate::include::v8_function::Function;
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_primitive::String;
use crate::include::v8_value::Value;
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::vector::{VectorSharedFunctionInfoHandle, vector};
use crate::src::api::api::{Utils, to_api_handle};
use crate::src::base::logging::{check, check_not_null};
use crate::src::base::strong_alias::AllowAllocation;
use crate::src::copies::lib::memory::make_unique_debug_scope_iterator;
use crate::src::debug::debug_scopes;
use crate::src::debug::debug::Debug;
use crate::src::debug::debug_evaluate::DebugEvaluate;
use crate::src::debug::debug_frames::FrameInspector;
use crate::src::debug::debug_interface::{ScopeIterator, Script, StackTraceIterator};
use crate::src::debug::debug_scope_iterator::DebugScopeIterator;
use crate::src::debug::debug_wasm_objects::get_wasm_scope_iterator;
use crate::src::debug::interface_types::Location;
use crate::src::execution::frames::{
    CommonFrame, DebuggableStackFrameIterator, FrameSummaries, FrameSummary, JavaScriptFrame, StackFrame, WasmFrame,
    WasmFrameSummary,
};
use crate::src::execution::interrupts_scope::SafeForInterruptsScope;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::stack_guard::StackGuard;
use crate::src::handles::handles::{DirectHandle, Handle, handle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::{script, string};
use crate::src::objects::casting::cast;
use crate::src::objects::contexts::Context;
use crate::src::objects::function_kind::{FunctionKind, is_resumable_function};
use crate::src::objects::heap_object::{is_context, is_script};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::object_predicates::is_smi_object;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball_predicates::is_tdz_hole_object;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::InternalizedString;
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::wasm::wasm_module::WasmFunction;
use crate::src::wasm::wasm_objects::WasmTrustedInstanceData;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugStackTraceIterator {
    pub base: StackTraceIterator,
    pub isolate: *mut Isolate,
    pub iterator: DebuggableStackFrameIterator,
    pub frame_inspector: unique_ptr<FrameInspector, default_delete<FrameInspector>>,
    pub inlined_frame_index: i32,
    pub is_top_frame: bool,
    pub resumable_fn_on_stack: bool,
}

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
    unsafe fn destroy(this: *mut DebugStackTraceIterator) { DebugStackTraceIterator::destroy(this) }
}

pub static DEBUG_STACK_TRACE_ITERATOR_VTABLE: rt::Const<(rt::VTable<DebugStackTraceIteratorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DebugStackTraceIteratorVtable {
            destroy: DebugStackTraceIterator::destroy,
            delete: |p0| unsafe {
                DebugStackTraceIterator::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            done: DebugStackTraceIterator::done,
            advance: DebugStackTraceIterator::advance,
            get_context_id: DebugStackTraceIterator::get_context_id,
            get_receiver: DebugStackTraceIterator::get_receiver,
            get_return_value: DebugStackTraceIterator::get_return_value,
            get_function_debug_name: DebugStackTraceIterator::get_function_debug_name,
            get_script: DebugStackTraceIterator::get_script,
            get_source_location: DebugStackTraceIterator::get_source_location,
            get_function_location: DebugStackTraceIterator::get_function_location,
            get_function: DebugStackTraceIterator::get_function,
            get_scope_iterator: DebugStackTraceIterator::get_scope_iterator,
            can_be_restarted: DebugStackTraceIterator::can_be_restarted,
            evaluate: |p0, p1, p2, p3| unsafe { DebugStackTraceIterator::evaluate(p0, rt::same_bytes(p1), p2, p3) },
        },
    },));

impl StackTraceIterator {
    pub unsafe fn create(isolate: *mut v8_isolate::Isolate, index: i32) -> unique_ptr<Self, default_delete<Self>> {
        let p = rt::operator_new(size_of::<DebugStackTraceIterator>()) as *mut DebugStackTraceIterator;
        DebugStackTraceIterator::construct(p, isolate as *mut Isolate, index);
        unique_ptr::with_p(p as *mut Self)
    }
}

impl DebugStackTraceIterator {
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, mut index: i32) {
        *(this as *mut StackTraceIterator) = StackTraceIterator::new();
        (*this).base.vptr = rt::table!(DEBUG_STACK_TRACE_ITERATOR_VTABLE);
        (*this).isolate = isolate;
        DebuggableStackFrameIterator::construct_with_id(
            &raw mut (*this).iterator,
            isolate,
            Debug::break_frame_id(Isolate::debug(isolate)),
        );
        (*this).frame_inspector = unique_ptr::<FrameInspector, default_delete<FrameInspector>>::new();
        (*this).is_top_frame = true;
        (*this).resumable_fn_on_stack = false;
        if DebuggableStackFrameIterator::done(&raw const (*this).iterator) {
            return;
        }
        Self::update_inline_frame_index_and_resumable_fn_on_stack(this);
        Self::advance(this);
        while !Self::done(this) && index > 0 {
            Self::advance(this);
            index -= 1;
        }
    }

    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<FrameInspector, default_delete<FrameInspector>>::destroy_2::<()>(&raw mut (*this).frame_inspector);
        StackTraceIterator::destroy(this as *mut StackTraceIterator);
    }

    pub unsafe fn done(this: *const Self) -> bool { DebuggableStackFrameIterator::done(&raw const (*this).iterator) }

    pub unsafe fn advance(this: *mut Self) {
        loop {
            (*this).inlined_frame_index = (*this).inlined_frame_index.wrapping_sub(1);
            while (*this).inlined_frame_index >= 0 {
                // Omit functions from native and extension scripts.
                if {
                    rt::temp!(t, FrameSummary);
                    FrameSummary::get(
                        t.p(),
                        DebuggableStackFrameIterator::frame(&raw const (*this).iterator),
                        (*this).inlined_frame_index,
                    );
                    FrameSummary::is_subject_to_debugging(t.live())
                } {
                    break;
                }
                (*this).is_top_frame = false;
                (*this).inlined_frame_index = (*this).inlined_frame_index.wrapping_sub(1);
            }
            if (*this).inlined_frame_index >= 0 {
                let p = rt::operator_new(size_of::<FrameInspector>()) as *mut FrameInspector;
                FrameInspector::construct(
                    p,
                    DebuggableStackFrameIterator::frame(&raw const (*this).iterator),
                    (*this).inlined_frame_index,
                    (*this).isolate,
                );
                unique_ptr::<FrameInspector, default_delete<FrameInspector>>::reset::<()>(
                    &raw mut (*this).frame_inspector,
                    p,
                );
                break;
            }
            (*this).is_top_frame = false;
            unique_ptr::<FrameInspector, default_delete<FrameInspector>>::reset::<()>(
                &raw mut (*this).frame_inspector,
                std::ptr::null_mut::<FrameInspector>(),
            );
            DebuggableStackFrameIterator::advance(&raw mut (*this).iterator);
            if DebuggableStackFrameIterator::done(&raw const (*this).iterator) {
                break;
            }
            Self::update_inline_frame_index_and_resumable_fn_on_stack(this);
        }
    }

    pub unsafe fn get_context_id(this: *const Self) -> i32 {
        let context = DirectHandle::<Object>::from_handle(FrameInspector::get_context((*this).frame_inspector.arrow()));
        if is_context(context.deref_object()) {
            let value = Context::debug_context_id(
                Context::native_context(
                    cast::<TaggedObject, Tagged<Context>, Context, Object>(context.deref_object()).arrow(),
                )
                .arrow() as *const Context,
            )
            .base;
            if is_smi_object(value) {
                return Smi::to_int(value);
            }
        }
        0
    }

    pub unsafe fn get_receiver(this: *const Self) -> MaybeLocal<Value> {
        if FrameInspector::is_java_script((*this).frame_inspector.arrow())
            && matches!(
                SharedFunctionInfo::kind(
                    JSFunction::shared(FrameInspector::get_function((*this).frame_inspector.arrow()).arrow().arrow())
                        .arrow()
                ),
                FunctionKind::ArrowFunction
            )
        {
            // FrameInspector is not able to get receiver for arrow function.
            // So let's try to fetch it using same logic as is used to retrieve 'this'
            // during DebugEvaluate::Local.
            let function =
                DirectHandle::<JSFunction>::from_handle(FrameInspector::get_function((*this).frame_inspector.arrow()));
            let context = DirectHandle::<Context>::with_object(
                JSFunction::context(function.arrow().arrow().arrow()),
                (*this).isolate,
            );
            // Arrow function defined in top level function without references to
            // variables may have NativeContext as context.
            if !Context::is_function_context(context.arrow().arrow().arrow()) {
                return MaybeLocal::new();
            }
            rt::object!(
                scope_iterator = debug_scopes::ScopeIterator::construct((*this).isolate, (*this).frame_inspector.get())
            );
            // We lookup this variable in function context only when it is used in arrow
            // function otherwise V8 can optimize it out.
            if !debug_scopes::ScopeIterator::closure_scope_has_this_reference(scope_iterator) {
                return MaybeLocal::new();
            }
            let slot_index = ScopeInfo::context_slot_index(
                Context::scope_info(context.arrow().arrow().arrow()).arrow(),
                <Tagged<string::String>>::from_tagged::<InternalizedString>(
                    FactoryBase::<Factory>::this_string::<Isolate>(
                        Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>
                    )
                    .deref(),
                ),
            );
            if slot_index < 0 {
                return MaybeLocal::new();
            }
            let value = DirectHandle::<Object>::with_object_object(
                Context::get_no_cell(context.arrow().arrow().arrow(), slot_index),
                (*this).isolate,
            );
            if is_tdz_hole_object(value.deref_object()) {
                return MaybeLocal::new();
            }
            return MaybeLocal::from_local(Utils::to_local_object(value));
        }
        let value = DirectHandle::<Object>::from_handle(FrameInspector::get_receiver((*this).frame_inspector.arrow()));
        if value.is_null() || (is_smi_object(value.deref_object()) || !is_tdz_hole_object(value.deref_object())) {
            return MaybeLocal::from_local(Utils::to_local_object(value));
        }
        MaybeLocal::new()
    }

    pub unsafe fn get_return_value(this: *const Self) -> Local<Value> {
        check!(!Self::done(this), c"!Done()");
        if (*this).frame_inspector.to_bool() && FrameInspector::is_wasm((*this).frame_inspector.arrow()) {
            return Local::new();
        }
        check_not_null!(
            DebuggableStackFrameIterator::frame(&raw const (*this).iterator),
            c"(iterator_.frame()) != nullptr"
        );
        let is_optimized = StackFrame::is_optimized_js(
            DebuggableStackFrameIterator::frame(&raw const (*this).iterator) as *const StackFrame,
        );
        if is_optimized
            || !(*this).is_top_frame
            || !Debug::is_break_at_return(
                Isolate::debug((*this).isolate),
                DebuggableStackFrameIterator::javascript_frame(&raw const (*this).iterator),
            )
        {
            return Local::new();
        }
        Utils::to_local::<Object, Value>(Debug::return_value_handle(Isolate::debug((*this).isolate)))
    }

    pub unsafe fn get_function_debug_name(this: *const Self) -> Local<String> {
        Utils::to_local_string(FrameInspector::get_function_name((*this).frame_inspector.arrow()))
    }

    pub unsafe fn get_script(this: *const Self) -> Local<Script> {
        let value =
            DirectHandle::<Object>::from_handle_script(FrameInspector::get_script((*this).frame_inspector.arrow()));
        if !is_script(value.deref_object()) {
            return Local::new();
        }
        to_api_handle::<Script>(DirectHandle::<Object>::from_direct_handle_script(cast::<
            DirectHandle<Object>,
            DirectHandle<script::Script>,
            script::Script,
            Object,
        >(value)))
    }

    pub unsafe fn get_source_location(this: *const Self) -> Location {
        let script = Self::get_script(this);
        if script.base.base.is_empty() {
            return {
                rt::local!(v = Location::construct());
                *v
            };
        }
        Script::get_source_location(
            Local::<Script>::arrow(&raw const script),
            FrameInspector::get_source_position((*this).frame_inspector.arrow()),
        )
    }

    pub unsafe fn get_function_location(this: *const Self) -> Location {
        let func = Self::get_function(this);
        if !func.base.base.is_empty() {
            return {
                rt::local!(
                    v = Location::construct_with_line_number(
                        Function::get_script_line_number(Local::<Function>::arrow(&raw const func)),
                        Function::get_script_column_number(Local::<Function>::arrow(&raw const func))
                    )
                );
                *v
            };
        }
        if StackFrame::is_wasm(DebuggableStackFrameIterator::frame(&raw const (*this).iterator) as *const StackFrame) {
            let frame =
                WasmFrame::cast(DebuggableStackFrameIterator::frame(&raw const (*this).iterator) as *mut StackFrame);
            let module = WasmTrustedInstanceData::module(WasmFrame::dyn_trusted_instance_data(frame).arrow());
            let func_index: u32 = {
                rt::temp!(t, FrameSummary);
                FrameSummary::get(t.p(), frame as *const CommonFrame, (*this).inlined_frame_index);
                WasmFrameSummary::function_index(FrameSummary::as_wasm(t.live()))
            };
            let offset = (*vector::<WasmFunction, allocator<WasmFunction>>::index(
                &raw const (*module).functions,
                func_index as usize,
            ))
            .code
            .offset();
            return {
                rt::local!(v = Location::construct_with_line_number(0, offset as i32));
                *v
            };
        }
        {
            rt::local!(v = Location::construct());
            *v
        }
    }

    pub unsafe fn get_function(this: *const Self) -> Local<Function> {
        if !FrameInspector::is_java_script((*this).frame_inspector.arrow()) {
            return Local::new();
        }
        Utils::to_local::<JSFunction, Function>(FrameInspector::get_function((*this).frame_inspector.arrow()))
    }

    pub unsafe fn get_shared_function_info(this: *const Self) -> Handle<SharedFunctionInfo> {
        if !FrameInspector::is_java_script((*this).frame_inspector.arrow()) {
            return Handle::new();
        }
        handle::<Tagged<SharedFunctionInfo>, SharedFunctionInfo>(
            JSFunction::shared(FrameInspector::get_function((*this).frame_inspector.arrow()).arrow().arrow()),
            (*this).isolate,
        )
    }

    pub unsafe fn get_scope_iterator(this: *const Self) -> unique_ptr<ScopeIterator, default_delete<ScopeIterator>> {
        if StackFrame::is_wasm(DebuggableStackFrameIterator::frame(&raw const (*this).iterator) as *const StackFrame) {
            return get_wasm_scope_iterator(WasmFrame::cast(DebuggableStackFrameIterator::frame(
                &raw const (*this).iterator,
            ) as *mut StackFrame));
        }
        unique_ptr::<ScopeIterator, default_delete<ScopeIterator>>::from_unique_ptr::<
            unique_ptr<DebugScopeIterator, default_delete<DebugScopeIterator>>,
            DebugScopeIterator,
        >(&mut rt::scoped(make_unique_debug_scope_iterator((*this).isolate, (*this).frame_inspector.get())).0)
    }

    pub unsafe fn can_be_restarted(this: *const Self) -> bool {
        if (*this).resumable_fn_on_stack {
            return false;
        }
        let frame = DebuggableStackFrameIterator::frame(&raw const (*this).iterator) as *mut StackFrame;
        // We do not support restarting WASM frames.

        if StackFrame::is_wasm(frame) {
            return false;
        }
        // Check that no embedder API calls are between the top-most frame, and the
        // current frame. While we *could* determine whether embedder
        // frames are safe to terminate (via the CallDepthScope chain), we don't know
        // if embedder frames would cancel the termination effectively breaking
        // restart frame.
        if (*Isolate::thread_local_top_mut((*this).isolate)).last_api_entry < StackFrame::fp(frame) {
            return false;
        }
        true
    }

    pub unsafe fn update_inline_frame_index_and_resumable_fn_on_stack(this: *mut Self) {
        check!(!DebuggableStackFrameIterator::done(&raw const (*this).iterator), c"!iterator_.done()");
        rt::local!(summaries, FrameSummaries);
        CommonFrame::dyn_summarize(
            summaries,
            DebuggableStackFrameIterator::frame(&raw const (*this).iterator),
            AllowAllocation::new(true),
        );
        let _summaries = rt::guard(summaries);
        (*this).inlined_frame_index = FrameSummaries::size(summaries);
        if (*this).resumable_fn_on_stack {
            return;
        }
        let frame = DebuggableStackFrameIterator::frame(&raw const (*this).iterator) as *mut StackFrame;
        if !StackFrame::is_javascript(frame) {
            return;
        }
        rt::scoped!(VectorSharedFunctionInfoHandle, shareds = VectorSharedFunctionInfoHandle::new());
        JavaScriptFrame::get_functions_handle(JavaScriptFrame::cast(frame), &raw mut shareds);
        for shared in rt::each(
            VectorSharedFunctionInfoHandle::begin_mut(&raw mut shareds).__i,
            VectorSharedFunctionInfoHandle::end_mut(&raw mut shareds).__i,
        ) {
            if is_resumable_function(SharedFunctionInfo::kind((*shared).arrow().arrow())) {
                (*this).resumable_fn_on_stack = true;
                return;
            }
        }
    }

    pub unsafe fn evaluate(
        this: *mut Self,
        source: Local<String>,
        throw_on_side_effect: bool,
        scope_index: i32,
    ) -> MaybeLocal<Value> {
        let mut value = DirectHandle::<Object>::new();
        rt::object!(
            safe_for_interrupt_scope = SafeForInterruptsScope::construct((*this).isolate, StackGuard::ALL_INTERRUPTS)
        );
        if !DebugEvaluate::local(
            (*this).isolate,
            StackFrame::id(DebuggableStackFrameIterator::frame(&raw const (*this).iterator) as *const StackFrame),
            (*this).inlined_frame_index,
            Utils::open_direct_handle_string(Local::<String>::deref(&raw const source)),
            throw_on_side_effect,
            scope_index,
        )
        .to_handle(&raw mut value)
        {
            return MaybeLocal::new();
        }
        MaybeLocal::from_local(Utils::to_local_object(value))
    }

    pub unsafe fn prepare_restart(this: *mut Self) {
        check!(!Self::done(this), c"!Done()");
        check!(Self::can_be_restarted(this), c"CanBeRestarted()");
        Debug::prepare_restart_frame(
            Isolate::debug((*this).isolate),
            DebuggableStackFrameIterator::javascript_frame(&raw const (*this).iterator),
            (*this).inlined_frame_index,
        );
    }
}
