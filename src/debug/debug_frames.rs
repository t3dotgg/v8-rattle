// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/debug/debug-frames.cc, src/debug/debug-frames.h

use crate::include::v8_source_location::SourceLocation;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::strong_alias::AllowAllocation;
use crate::src::copies::base::logging::CmpEQImpl_fae9;
use crate::src::copies::lib::__memory::unique_ptr::unique_ptr_DeoptimizedFrameInfo;
use crate::src::copies::lib::__optional::optional::optional_DisallowSandboxAccess;
use crate::src::debug::debug::Debug;
use crate::src::debug::debug_wasm_objects::GetWasmFunctionDebugName;
use crate::src::deoptimizer::deoptimized_frame_info::DeoptimizedFrameInfo;
use crate::src::deoptimizer::deoptimizer::Deoptimizer;
use crate::src::execution::frames::{
    CommonFrame, CommonFrameWithJSLinkage, CommonFrame_vtable, FrameSummary, FrameSummary_JavaScriptFrameSummary,
    FrameSummary_WasmFrameSummary, InterpretedFrame, JavaScriptFrame, JavaScriptStackFrameIterator, StackFrame,
    UnoptimizedJSFrame, WasmFrame, WasmFrame_vtable,
};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::thread_local_top::ThreadLocalTop;
use crate::src::execution::v8threads::ThreadVisitor;
use crate::src::handles::handles::{
    DirectHandle_JSFunction, DirectHandle_ScopeInfo, DirectHandle_String_, DirectHandle_WasmTrustedInstanceData,
    Handle_JSFunction, Handle_Object, Handle_Script, handle_Object, handle_WasmTrustedInstanceData,
};
use crate::src::objects::casting::Cast_Script_Object_Handle;
use crate::src::objects::debug_objects::DebugInfo;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::tagged::{Tagged_JSFunction, Tagged_SharedFunctionInfo};

impl FrameInspector {
    pub unsafe fn ctor(this: *mut Self, frame: *mut CommonFrame, inlined_frame_index: i32, isolate: *mut Isolate) {
        (*this).frame_ = frame;
        (*this).inlined_frame_index_ = inlined_frame_index;
        (*this).deoptimized_frame_ = unique_ptr_DeoptimizedFrameInfo::new_badc();
        (*this).isolate_ = isolate;
        (*this).script_ = Handle_Script::new();
        (*this).receiver_ = Handle_Object::new();
        (*this).function_ = Handle_JSFunction::new();
        (*this).source_position_ = -1;
        (*this).is_optimized_ = false;
        (*this).is_constructor_ = false;
        // Extract the relevant information from the frame summary and discard it.
        rt::large!(summary, FrameSummary);
        FrameSummary::Get(summary, frame, inlined_frame_index);
        let _summary = rt::guard(summary);
        FrameSummary::EnsureSourcePositionsAvailable(summary);
        (*this).is_constructor_ = FrameSummary::is_constructor(summary);
        (*this).source_position_ = FrameSummary::SourcePosition(summary);
        (*this).script_ = Cast_Script_Object_Handle(FrameSummary::script(summary), SourceLocation::CurrentIfDebug());
        (*this).receiver_ = FrameSummary::receiver(summary);
        if FrameSummary::IsJavaScript(summary) {
            (*this).function_ = FrameSummary_JavaScriptFrameSummary::function(FrameSummary::AsJavaScript(summary));
        }
        let js_frame: *mut JavaScriptFrame = if StackFrame::is_javascript(frame as *const StackFrame) {
            Self::javascript_frame(this)
        } else {
            std::ptr::null_mut::<JavaScriptFrame>()
        };
        (*this).is_optimized_ = !js_frame.is_null() && JavaScriptFrame::is_optimized(js_frame);
        // Calculate the deoptimized frame.
        if (*this).is_optimized_ {
            unique_ptr_DeoptimizedFrameInfo::reset(
                &raw mut (*this).deoptimized_frame_,
                Deoptimizer::DebuggerInspectableFrame(js_frame, inlined_frame_index, isolate),
            );
        }
    }

    // Destructor needs to be defined in the .cc file, because it instantiates
    // std::unique_ptr destructors but the types are not known in the header.
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_DeoptimizedFrameInfo::dtor(&raw mut (*this).deoptimized_frame_); }

    pub unsafe fn javascript_frame(this: *mut Self) -> *mut JavaScriptFrame {
        JavaScriptFrame::cast((*this).frame_ as *mut StackFrame)
    }

    pub unsafe fn GetParameter(this: *mut Self, index: i32) -> Handle_Object {
        if (*this).is_optimized_ {
            return DeoptimizedFrameInfo::GetParameter((*this).deoptimized_frame_.op_arrow(), index);
        }
        let this_1 = Self::javascript_frame(this) as *const CommonFrameWithJSLinkage;
        handle_Object(CommonFrameWithJSLinkage::GetParameter(this_1, index), (*this).isolate_)
    }

    pub unsafe fn GetExpression(this: *mut Self, index: i32) -> Handle_Object {
        if (*this).is_optimized_ {
            DeoptimizedFrameInfo::GetExpression((*this).deoptimized_frame_.op_arrow(), index)
        } else {
            handle_Object(CommonFrame::GetExpression((*this).frame_, index), (*this).isolate_)
        }
    }

    pub unsafe fn GetContext(this: *mut Self) -> Handle_Object {
        if (*this).deoptimized_frame_.to_bool() {
            DeoptimizedFrameInfo::GetContext((*this).deoptimized_frame_.op_arrow())
        } else {
            handle_Object(
                ((**((*this).frame_ as *const *const CommonFrame_vtable)).context)((*this).frame_),
                (*this).isolate_,
            )
        }
    }

    pub unsafe fn GetFunctionName(this: *mut Self) -> DirectHandle_String_ {
        if Self::IsWasm(this) {
            let wasm_frame = WasmFrame::cast((*this).frame_ as *mut StackFrame);
            let instance_data = handle_WasmTrustedInstanceData(
                ((**(wasm_frame as *const *const WasmFrame_vtable)).trusted_instance_data)(wasm_frame),
                (*this).isolate_,
            );
            let top_func_index: i32 = {
                rt::large_temp!(t_1, FrameSummary);
                FrameSummary::Get(t_1.p(), wasm_frame as *const CommonFrame, (*this).inlined_frame_index_);
                FrameSummary_WasmFrameSummary::function_index(FrameSummary::AsWasm(t_1.live())) as i32
            };
            return GetWasmFunctionDebugName(
                (*this).isolate_,
                DirectHandle_WasmTrustedInstanceData::new_WasmTrustedInstanceData(instance_data),
                top_func_index as u32,
            );
        }
        JSFunction::GetDebugName(
            (*this).isolate_,
            DirectHandle_JSFunction::new_JSFunction((*this).function_),
            AllowAllocation::new(true),
        )
    }

    pub unsafe fn IsWasm(this: *mut Self) -> bool { StackFrame::is_wasm((*this).frame_ as *const StackFrame) }

    pub unsafe fn IsJavaScript(this: *mut Self) -> bool {
        StackFrame::is_javascript((*this).frame_ as *const StackFrame)
    }

    pub unsafe fn ParameterIsShadowedByContextLocal(
        this: *mut Self,
        info: DirectHandle_ScopeInfo,
        parameter_name: DirectHandle_String_,
    ) -> bool {
        ScopeInfo::ContextSlotIndex(info.op_arrow().op_arrow().op_arrow(), parameter_name.op_deref()) != -1
    }
}

impl RedirectActiveFunctions {
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        shared: Tagged_SharedFunctionInfo,
        mode: RedirectActiveFunctions_Mode,
    ) {
        *(this as *mut ThreadVisitor) = ThreadVisitor::new();
        (*this).base.vptr = &raw const RedirectActiveFunctions_VTABLE.0.0.slots as *const rt::Table;
        (*this).shared_ = shared;
        (*this).mode_ = mode;
    }

    pub unsafe fn VisitThread(this: *mut Self, isolate: *mut Isolate, top: *mut ThreadLocalTop) {
        let debug_info = SharedFunctionInfo::GetDebugInfo((*this).shared_.op_arrow(), isolate);
        let original_bytecode = DebugInfo::OriginalBytecodeArray(debug_info.op_arrow(), isolate);
        let debug_bytecode = DebugInfo::DebugBytecodeArray(debug_info.op_arrow(), isolate);
        {
            let mut it = rt::room!(JavaScriptStackFrameIterator);
            JavaScriptStackFrameIterator::ctor_ThreadLocalTop_ptr(&raw mut it, isolate, top);
            while !JavaScriptStackFrameIterator::done(&raw const it) {
                'next: {
                    let frame = JavaScriptStackFrameIterator::frame(&raw const it);
                    // Skip live-edited frames, they'll be restarted from scratch anyway.
                    if Debug::ShouldRestartFrame(Isolate::debug(isolate), StackFrame::id(frame as *const StackFrame)) {
                        break 'next;
                    }
                    let function: Tagged_JSFunction = JavaScriptFrame::function(frame);
                    if !StackFrame::is_interpreted(frame as *const StackFrame) {
                        break 'next;
                    }
                    if JSFunction::shared(function.op_arrow()).base.base.op_ne_1_usize((*this).shared_.base.base) {
                        break 'next;
                    }
                    let interpreted_frame = frame as *mut InterpretedFrame;
                    if (*this).mode_ == redirect_active_functions_mode::kUseDebugBytecode {
                        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
                        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
                            &raw mut no_sandbox_access,
                            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
                        );
                        let _cmp = CmpEQImpl_fae9(
                            UnoptimizedJSFrame::GetBytecodeArray(interpreted_frame as *const UnoptimizedJSFrame),
                            original_bytecode,
                        );
                        rt::check!(_cmp, V8_Fatal, c"interpreted_frame->GetBytecodeArray() == original_bytecode");
                        InterpretedFrame::PatchBytecodeArray(interpreted_frame, debug_bytecode);
                    } else {
                        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
                        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
                            &raw mut no_sandbox_access,
                            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
                        );
                        let _cmp = CmpEQImpl_fae9(
                            UnoptimizedJSFrame::GetBytecodeArray(interpreted_frame as *const UnoptimizedJSFrame),
                            debug_bytecode,
                        );
                        rt::check!(_cmp, V8_Fatal, c"interpreted_frame->GetBytecodeArray() == debug_bytecode");
                        InterpretedFrame::PatchBytecodeArray(interpreted_frame, original_bytecode);
                    }
                }
                JavaScriptStackFrameIterator::Advance(&raw mut it);
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameInspector {
    pub frame_: *mut CommonFrame,
    pub inlined_frame_index_: i32,
    pub deoptimized_frame_: unique_ptr_DeoptimizedFrameInfo,
    pub isolate_: *mut Isolate,
    pub script_: Handle_Script,
    pub receiver_: Handle_Object,
    pub function_: Handle_JSFunction,
    pub source_position_: i32,
    pub is_optimized_: bool,
    pub is_constructor_: bool,
}

impl FrameInspector {
    #[inline]
    pub unsafe fn GetFunction(this: *const Self) -> Handle_JSFunction { (*this).function_ }

    #[inline]
    pub unsafe fn GetScript(this: *mut Self) -> Handle_Script { (*this).script_ }

    #[inline]
    pub unsafe fn GetSourcePosition(this: *mut Self) -> i32 { (*this).source_position_ }

    #[inline]
    pub unsafe fn GetReceiver(this: *mut Self) -> Handle_Object { (*this).receiver_ }

    #[inline]
    pub unsafe fn inlined_frame_index(this: *const Self) -> i32 { (*this).inlined_frame_index_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedirectActiveFunctions_vtable {
    pub VisitThread: unsafe fn(*mut RedirectActiveFunctions, *mut Isolate, *mut ThreadLocalTop),
    pub destroy: unsafe fn(*mut RedirectActiveFunctions),
    pub delete: unsafe fn(*mut RedirectActiveFunctions),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedirectActiveFunctions {
    pub base: ThreadVisitor,
    pub shared_: Tagged_SharedFunctionInfo,
    pub mode_: RedirectActiveFunctions_Mode,
}

pub static RedirectActiveFunctions_VTABLE: rt::Const<(rt::VTable<RedirectActiveFunctions_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RedirectActiveFunctions_vtable {
            VisitThread: RedirectActiveFunctions::VisitThread,
            destroy: RedirectActiveFunctions::dtor,
            delete: |p0| unsafe {
                RedirectActiveFunctions::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl RedirectActiveFunctions {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ThreadVisitor::dtor(this as *mut ThreadVisitor); }
}

pub type RedirectActiveFunctions_Mode = i32;
pub mod redirect_active_functions_mode {
    pub const kUseOriginalBytecode: i32 = 0;
    pub const kUseDebugBytecode: i32 = 1;
}
