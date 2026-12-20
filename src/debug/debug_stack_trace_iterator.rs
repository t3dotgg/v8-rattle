// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/debug/debug-stack-trace-iterator.cc, src/debug/debug-stack-trace-iterator.h

use crate::include::v8_function::Function;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{Local_Function, Local_String_, Local_Value, MaybeLocal_Value, v8_Local_Script_dacc5};
use crate::include::v8_source_location::SourceLocation;
use crate::src::api::api::{Utils, v8_ToApiHandle_Script_DirectHandle_Object_315_a5df6};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::strong_alias::AllowAllocation;
use crate::src::copies::lib::__memory::unique_ptr::{
    make_unique_64cd, unique_ptr_FrameInspector, unique_ptr_ScopeIterator, unique_ptr_StackTraceIterator,
};
use crate::src::copies::lib::__vector::vector::{vector_Handle_SharedFunctionInfo, vector_WasmFunction};
use crate::src::debug::debug::Debug;
use crate::src::debug::debug_evaluate::DebugEvaluate;
use crate::src::debug::debug_frames::FrameInspector;
use crate::src::debug::debug_interface::{Script, StackTraceIterator};
use crate::src::debug::debug_scopes::ScopeIterator;
use crate::src::debug::debug_wasm_objects::GetWasmScopeIterator;
use crate::src::debug::interface_types::Location;
use crate::src::execution::frames::{
    CommonFrame, CommonFrame_vtable, DebuggableStackFrameIterator, FrameSummaries, FrameSummary,
    FrameSummary_WasmFrameSummary, JavaScriptFrame, StackFrame, WasmFrame, WasmFrame_vtable,
};
use crate::src::execution::interrupts_scope::SafeForInterruptsScope;
use crate::src::execution::stack_guard::StackGuard;
use crate::src::handles::handles::{
    DirectHandle_Context, DirectHandle_JSFunction, DirectHandle_Object, Handle_SharedFunctionInfo,
    handle_SharedFunctionInfo,
};
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::objects::casting::{Cast_Context_Object_Tagged, Cast_Script_Object_DirectHandle};
use crate::src::objects::contexts::Context;
use crate::src::objects::function_kind::{IsResumableFunction, function_kind};
use crate::src::objects::heap_object::{IsContext, IsScript};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::object_predicates::IsSmi_Tagged_Object;
use crate::src::objects::oddball_predicates::IsTdzHole;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::Tagged_String_;
use crate::src::wasm::wasm_objects::WasmTrustedInstanceData;

impl StackTraceIterator {
    pub unsafe fn Create(isolate: *mut Isolate, index: i32) -> unique_ptr_StackTraceIterator {
        let p_1 = rt::operator_new(size_of::<DebugStackTraceIterator>()) as *mut DebugStackTraceIterator;
        DebugStackTraceIterator::ctor(p_1, isolate as *mut crate::src::execution::isolate::Isolate, index);
        unique_ptr_StackTraceIterator::new_432d(p_1 as *mut Self)
    }
}

impl DebugStackTraceIterator {
    pub unsafe fn ctor(this: *mut Self, isolate: *mut crate::src::execution::isolate::Isolate, mut index: i32) {
        *(this as *mut StackTraceIterator) = StackTraceIterator::new();
        (*this).base.vptr = &raw const DebugStackTraceIterator_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_ = isolate;
        DebuggableStackFrameIterator::ctor_StackFrameId(
            &raw mut (*this).iterator_,
            isolate,
            Debug::break_frame_id(crate::src::execution::isolate::Isolate::debug(isolate)),
        );
        (*this).frame_inspector_ = unique_ptr_FrameInspector::new_default_delete_FrameInspector_0();
        (*this).is_top_frame_ = true;
        (*this).resumable_fn_on_stack_ = false;
        if DebuggableStackFrameIterator::done(&raw const (*this).iterator_) {
            return;
        }
        Self::UpdateInlineFrameIndexAndResumableFnOnStack(this);
        Self::Advance(this);
        while !Self::Done(this) && index > 0 {
            Self::Advance(this);
            index = index.wrapping_sub(1);
        }
    }

    pub unsafe fn dtor(this: *mut Self) {
        unique_ptr_FrameInspector::dtor(&raw mut (*this).frame_inspector_);
        StackTraceIterator::dtor(this as *mut StackTraceIterator);
    }

    pub unsafe fn Done(this: *const Self) -> bool { DebuggableStackFrameIterator::done(&raw const (*this).iterator_) }

    pub unsafe fn Advance(this: *mut Self) {
        loop {
            (*this).inlined_frame_index_ = (*this).inlined_frame_index_.wrapping_sub(1);
            while (*this).inlined_frame_index_ >= 0 {
                // Omit functions from native and extension scripts.
                if {
                    rt::large_temp!(t_1, FrameSummary);
                    FrameSummary::Get(
                        t_1.p(),
                        DebuggableStackFrameIterator::frame(&raw const (*this).iterator_),
                        (*this).inlined_frame_index_,
                    );
                    FrameSummary::is_subject_to_debugging(t_1.live())
                } {
                    break;
                }
                (*this).is_top_frame_ = false;
                (*this).inlined_frame_index_ = (*this).inlined_frame_index_.wrapping_sub(1);
            }
            if (*this).inlined_frame_index_ >= 0 {
                let p_2 = rt::operator_new(size_of::<FrameInspector>()) as *mut FrameInspector;
                FrameInspector::ctor(
                    p_2,
                    DebuggableStackFrameIterator::frame(&raw const (*this).iterator_),
                    (*this).inlined_frame_index_,
                    (*this).isolate_,
                );
                unique_ptr_FrameInspector::reset(&raw mut (*this).frame_inspector_, p_2);
                break;
            }
            (*this).is_top_frame_ = false;
            unique_ptr_FrameInspector::reset(&raw mut (*this).frame_inspector_, std::ptr::null_mut::<FrameInspector>());
            DebuggableStackFrameIterator::Advance(&raw mut (*this).iterator_);
            if DebuggableStackFrameIterator::done(&raw const (*this).iterator_) {
                break;
            }
            Self::UpdateInlineFrameIndexAndResumableFnOnStack(this);
        }
    }

    pub unsafe fn GetContextId(this: *const Self) -> i32 {
        let context = DirectHandle_Object::new_Object(FrameInspector::GetContext((*this).frame_inspector_.op_arrow()));
        if IsContext(context.op_deref()) {
            let value = Context::debug_context_id(
                Context::native_context(
                    Cast_Context_Object_Tagged(context.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
                )
                .op_arrow() as *const Context,
            )
            .base;
            if IsSmi_Tagged_Object(value) {
                return Smi::ToInt(value);
            }
        }
        0
    }

    pub unsafe fn GetReceiver(this: *const Self) -> MaybeLocal_Value {
        if FrameInspector::IsJavaScript((*this).frame_inspector_.op_arrow())
            && SharedFunctionInfo::kind(
                JSFunction::shared(
                    FrameInspector::GetFunction((*this).frame_inspector_.op_arrow()).op_arrow().op_arrow(),
                )
                .op_arrow(),
            ) == function_kind::kArrowFunction
        {
            // FrameInspector is not able to get receiver for arrow function.
            // So let's try to fetch it using same logic as is used to retrieve 'this'
            // during DebugEvaluate::Local.
            let function = DirectHandle_JSFunction::new_JSFunction(FrameInspector::GetFunction(
                (*this).frame_inspector_.op_arrow(),
            ));
            let context = DirectHandle_Context::new_Tagged_Context_Isolate_ptr(
                JSFunction::context(function.op_arrow().op_arrow().op_arrow()),
                (*this).isolate_,
            );
            // Arrow function defined in top level function without references to
            // variables may have NativeContext as context.
            if !Context::IsFunctionContext(context.op_arrow().op_arrow().op_arrow()) {
                return MaybeLocal_Value::new();
            }
            let mut scope_iterator = rt::room!(ScopeIterator);
            ScopeIterator::ctor(&raw mut scope_iterator, (*this).isolate_, (*this).frame_inspector_.get());
            let _scope_iterator = rt::guard(&raw mut scope_iterator);
            // We lookup this variable in function context only when it is used in arrow
            // function otherwise V8 can optimize it out.
            if !ScopeIterator::ClosureScopeHasThisReference(&raw const scope_iterator) {
                return MaybeLocal_Value::new();
            }
            let slot_index = ScopeInfo::ContextSlotIndex(
                Context::scope_info(context.op_arrow().op_arrow().op_arrow()).op_arrow(),
                Tagged_String_::new_InternalizedString(
                    FactoryBase_Factory::this_string(
                        crate::src::execution::isolate::Isolate::factory((*this).isolate_) as *mut FactoryBase_Factory,
                    )
                    .op_deref(),
                ),
            );
            if slot_index < 0 {
                return MaybeLocal_Value::new();
            }
            let value = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
                Context::GetNoCell(context.op_arrow().op_arrow().op_arrow(), slot_index),
                (*this).isolate_,
            );
            if IsTdzHole(value.op_deref()) {
                return MaybeLocal_Value::new();
            }
            return MaybeLocal_Value::new_Value(Utils::ToLocal_DirectHandle_Object(value));
        }
        let value = DirectHandle_Object::new_Object(FrameInspector::GetReceiver((*this).frame_inspector_.op_arrow()));
        if value.is_null() || (IsSmi_Tagged_Object(value.op_deref()) || !IsTdzHole(value.op_deref())) {
            return MaybeLocal_Value::new_Value(Utils::ToLocal_DirectHandle_Object(value));
        }
        MaybeLocal_Value::new()
    }

    pub unsafe fn GetReturnValue(this: *const Self) -> Local_Value {
        rt::check!(!Self::Done(this), V8_Fatal, c"!Done()");
        if (*this).frame_inspector_.to_bool() && FrameInspector::IsWasm((*this).frame_inspector_.op_arrow()) {
            return Local_Value::new();
        }
        rt::check!(
            !DebuggableStackFrameIterator::frame(&raw const (*this).iterator_).is_null(),
            V8_Fatal,
            c"(iterator_.frame()) != nullptr"
        );
        let is_optimized = StackFrame::is_optimized_js(
            DebuggableStackFrameIterator::frame(&raw const (*this).iterator_) as *const StackFrame,
        );
        if is_optimized
            || !(*this).is_top_frame_
            || !Debug::IsBreakAtReturn(
                crate::src::execution::isolate::Isolate::debug((*this).isolate_),
                DebuggableStackFrameIterator::javascript_frame(&raw const (*this).iterator_),
            )
        {
            return Local_Value::new();
        }
        Utils::ToLocal_Handle_Object(Debug::return_value_handle(crate::src::execution::isolate::Isolate::debug(
            (*this).isolate_,
        )))
    }

    pub unsafe fn GetFunctionDebugName(this: *const Self) -> Local_String_ {
        Utils::ToLocal_DirectHandle_String_(FrameInspector::GetFunctionName((*this).frame_inspector_.op_arrow()))
    }

    pub unsafe fn GetScript(this: *const Self) -> v8_Local_Script_dacc5 {
        let value = DirectHandle_Object::new_Script(FrameInspector::GetScript((*this).frame_inspector_.op_arrow()));
        if !IsScript(value.op_deref()) {
            return v8_Local_Script_dacc5::new();
        }
        v8_ToApiHandle_Script_DirectHandle_Object_315_a5df6(DirectHandle_Object::new_Script_DirectHandle_Script(
            Cast_Script_Object_DirectHandle(value, SourceLocation::CurrentIfDebug()),
        ))
    }

    pub unsafe fn GetSourceLocation(this: *const Self) -> Location {
        let script = Self::GetScript(this);
        if script.base.base.IsEmpty() {
            return {
                let mut v_1 = rt::room!(Location);
                Location::ctor(&raw mut v_1);
                v_1
            };
        }
        Script::GetSourceLocation(
            v8_Local_Script_dacc5::op_arrow(&raw const script),
            FrameInspector::GetSourcePosition((*this).frame_inspector_.op_arrow()),
        )
    }

    pub unsafe fn GetFunctionLocation(this: *const Self) -> Location {
        let func = Self::GetFunction(this);
        if !func.base.base.IsEmpty() {
            return {
                let mut v_1 = rt::room!(Location);
                Location::ctor_i32(
                    &raw mut v_1,
                    Function::GetScriptLineNumber(Local_Function::op_arrow(&raw const func)),
                    Function::GetScriptColumnNumber(Local_Function::op_arrow(&raw const func)),
                );
                v_1
            };
        }
        if StackFrame::is_wasm(DebuggableStackFrameIterator::frame(&raw const (*this).iterator_) as *const StackFrame) {
            let frame =
                WasmFrame::cast(DebuggableStackFrameIterator::frame(&raw const (*this).iterator_) as *mut StackFrame);
            let module = WasmTrustedInstanceData::module(
                ((**(frame as *const *const WasmFrame_vtable)).trusted_instance_data)(frame).op_arrow(),
            );
            let func_index: u32 = {
                rt::large_temp!(t_2, FrameSummary);
                FrameSummary::Get(t_2.p(), frame as *const CommonFrame, (*this).inlined_frame_index_);
                FrameSummary_WasmFrameSummary::function_index(FrameSummary::AsWasm(t_2.live()))
            };
            let offset: u32 =
                (*vector_WasmFunction::op_index_const(&raw const (*module).functions, func_index as usize))
                    .code
                    .offset();
            return {
                let mut v_3 = rt::room!(Location);
                Location::ctor_i32(&raw mut v_3, 0, offset as i32);
                v_3
            };
        }
        {
            let mut v_4 = rt::room!(Location);
            Location::ctor(&raw mut v_4);
            v_4
        }
    }

    pub unsafe fn GetFunction(this: *const Self) -> Local_Function {
        if !FrameInspector::IsJavaScript((*this).frame_inspector_.op_arrow()) {
            return Local_Function::new();
        }
        Utils::ToLocal_Handle_JSFunction(FrameInspector::GetFunction((*this).frame_inspector_.op_arrow()))
    }

    pub unsafe fn GetSharedFunctionInfo(this: *const Self) -> Handle_SharedFunctionInfo {
        if !FrameInspector::IsJavaScript((*this).frame_inspector_.op_arrow()) {
            return Handle_SharedFunctionInfo::new();
        }
        handle_SharedFunctionInfo(
            JSFunction::shared(FrameInspector::GetFunction((*this).frame_inspector_.op_arrow()).op_arrow().op_arrow()),
            (*this).isolate_,
        )
    }

    pub unsafe fn GetScopeIterator(this: *const Self) -> unique_ptr_ScopeIterator {
        if StackFrame::is_wasm(DebuggableStackFrameIterator::frame(&raw const (*this).iterator_) as *const StackFrame) {
            return GetWasmScopeIterator(WasmFrame::cast(DebuggableStackFrameIterator::frame(
                &raw const (*this).iterator_,
            ) as *mut StackFrame));
        }
        unique_ptr_ScopeIterator::new_ee23(
            &mut rt::scoped(make_unique_64cd((*this).isolate_, (*this).frame_inspector_.get())).0,
        )
    }

    pub unsafe fn CanBeRestarted(this: *const Self) -> bool {
        if (*this).resumable_fn_on_stack_ {
            return false;
        }
        let frame = DebuggableStackFrameIterator::frame(&raw const (*this).iterator_) as *mut StackFrame;
        if StackFrame::is_wasm(frame) {
            return false;
        }
        // Check that no embedder API calls are between the top-most frame, and the
        // current frame. While we *could* determine whether embedder
        // frames are safe to terminate (via the CallDepthScope chain), we don't know
        // if embedder frames would cancel the termination effectively breaking
        // restart frame.
        if (*crate::src::execution::isolate::Isolate::thread_local_top((*this).isolate_)).last_api_entry_
            < StackFrame::fp(frame)
        {
            return false;
        }
        true
    }

    pub unsafe fn UpdateInlineFrameIndexAndResumableFnOnStack(this: *mut Self) {
        rt::check!(!DebuggableStackFrameIterator::done(&raw const (*this).iterator_), V8_Fatal, c"!iterator_.done()");
        rt::large!(summaries, FrameSummaries);
        let this_1 = DebuggableStackFrameIterator::frame(&raw const (*this).iterator_) as *const CommonFrame;
        ((**(this_1 as *const *const CommonFrame_vtable)).Summarize)(
            summaries,
            this_1,
            rt::same_bytes(AllowAllocation::new(true)),
        );
        let _summaries = rt::guard(summaries);
        (*this).inlined_frame_index_ = FrameSummaries::size(summaries);
        if (*this).resumable_fn_on_stack_ {
            return;
        }
        let frame = DebuggableStackFrameIterator::frame(&raw const (*this).iterator_) as *mut StackFrame;
        if !StackFrame::is_javascript(frame) {
            return;
        }
        let mut shareds = vector_Handle_SharedFunctionInfo::new();
        let _shareds = rt::guard(&raw mut shareds);
        JavaScriptFrame::GetFunctions(JavaScriptFrame::cast(frame), &raw mut shareds);
        for shared in rt::each(
            vector_Handle_SharedFunctionInfo::begin(&raw mut shareds).__i_,
            vector_Handle_SharedFunctionInfo::end(&raw mut shareds).__i_,
        ) {
            if IsResumableFunction(SharedFunctionInfo::kind((*shared).op_arrow().op_arrow())) {
                (*this).resumable_fn_on_stack_ = true;
                return;
            }
        }
    }

    pub unsafe fn Evaluate(
        this: *mut Self,
        source: Local_String_,
        throw_on_side_effect: bool,
        scope_index: i32,
    ) -> MaybeLocal_Value {
        let mut value = DirectHandle_Object::new();
        let mut safe_for_interrupt_scope = rt::room!(SafeForInterruptsScope);
        SafeForInterruptsScope::ctor(&raw mut safe_for_interrupt_scope, (*this).isolate_, StackGuard::ALL_INTERRUPTS);
        let _safe_for_interrupt_scope = rt::guard(&raw mut safe_for_interrupt_scope);
        if !DebugEvaluate::Local(
            (*this).isolate_,
            StackFrame::id(DebuggableStackFrameIterator::frame(&raw const (*this).iterator_) as *const StackFrame),
            (*this).inlined_frame_index_,
            Utils::OpenDirectHandle_String__ptr(Local_String_::op_deref(&raw const source), false),
            throw_on_side_effect,
            scope_index,
        )
        .ToHandle_Object(&raw mut value)
        {
            return MaybeLocal_Value::new();
        }
        MaybeLocal_Value::new_Value(Utils::ToLocal_DirectHandle_Object(value))
    }

    pub unsafe fn PrepareRestart(this: *mut Self) {
        rt::check!(!Self::Done(this), V8_Fatal, c"!Done()");
        rt::check!(Self::CanBeRestarted(this), V8_Fatal, c"CanBeRestarted()");
        Debug::PrepareRestartFrame(
            crate::src::execution::isolate::Isolate::debug((*this).isolate_),
            DebuggableStackFrameIterator::javascript_frame(&raw const (*this).iterator_),
            (*this).inlined_frame_index_,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugStackTraceIterator {
    pub base: StackTraceIterator,
    pub isolate_: *mut crate::src::execution::isolate::Isolate,
    pub iterator_: DebuggableStackFrameIterator,
    pub frame_inspector_: unique_ptr_FrameInspector,
    pub inlined_frame_index_: i32,
    pub is_top_frame_: bool,
    pub resumable_fn_on_stack_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugStackTraceIterator_vtable {
    pub destroy: unsafe fn(*mut DebugStackTraceIterator),
    pub delete: unsafe fn(*mut DebugStackTraceIterator),
    pub Done: unsafe fn(*const DebugStackTraceIterator) -> bool,
    pub Advance: unsafe fn(*mut DebugStackTraceIterator),
    pub GetContextId: unsafe fn(*const DebugStackTraceIterator) -> i32,
    pub GetReceiver: unsafe fn(*const DebugStackTraceIterator) -> MaybeLocal_Value,
    pub GetReturnValue: unsafe fn(*const DebugStackTraceIterator) -> Local_Value,
    pub GetFunctionDebugName: unsafe fn(*const DebugStackTraceIterator) -> Local_String_,
    pub GetScript: unsafe fn(*const DebugStackTraceIterator) -> v8_Local_Script_dacc5,
    pub GetSourceLocation: unsafe fn(*const DebugStackTraceIterator) -> Location,
    pub GetFunctionLocation: unsafe fn(*const DebugStackTraceIterator) -> Location,
    pub GetFunction: unsafe fn(*const DebugStackTraceIterator) -> Local_Function,
    pub GetScopeIterator: unsafe fn(*const DebugStackTraceIterator) -> unique_ptr_ScopeIterator,
    pub CanBeRestarted: unsafe fn(*const DebugStackTraceIterator) -> bool,
    pub Evaluate: unsafe fn(*mut DebugStackTraceIterator, usize, bool, i32) -> MaybeLocal_Value,
}

impl rt::Destroy for DebugStackTraceIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut DebugStackTraceIterator) { DebugStackTraceIterator::dtor(this) }
}

pub static DebugStackTraceIterator_VTABLE: rt::Const<(rt::VTable<DebugStackTraceIterator_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DebugStackTraceIterator_vtable {
            destroy: DebugStackTraceIterator::dtor,
            delete: |p0| unsafe {
                DebugStackTraceIterator::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Done: DebugStackTraceIterator::Done,
            Advance: DebugStackTraceIterator::Advance,
            GetContextId: DebugStackTraceIterator::GetContextId,
            GetReceiver: DebugStackTraceIterator::GetReceiver,
            GetReturnValue: DebugStackTraceIterator::GetReturnValue,
            GetFunctionDebugName: DebugStackTraceIterator::GetFunctionDebugName,
            GetScript: DebugStackTraceIterator::GetScript,
            GetSourceLocation: DebugStackTraceIterator::GetSourceLocation,
            GetFunctionLocation: DebugStackTraceIterator::GetFunctionLocation,
            GetFunction: DebugStackTraceIterator::GetFunction,
            GetScopeIterator: DebugStackTraceIterator::GetScopeIterator,
            CanBeRestarted: DebugStackTraceIterator::CanBeRestarted,
            Evaluate: |p0, p1, p2, p3| unsafe { DebugStackTraceIterator::Evaluate(p0, rt::same_bytes(p1), p2, p3) },
        },
    },));
