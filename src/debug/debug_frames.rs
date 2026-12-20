// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/debug/debug-frames.cc, src/debug/debug-frames.h

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::lib::memory::UniquePtrDeoptimizedFrameInfo;
use crate::opaque::AllowAllocationTag;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::debug::debug::Debug;
use crate::src::debug::debug_wasm_objects::get_wasm_function_debug_name;
use crate::src::deoptimizer::deoptimized_frame_info::DeoptimizedFrameInfo;
use crate::src::deoptimizer::deoptimizer::Deoptimizer;
use crate::src::execution::frames::{
    CommonFrame, CommonFrameVtable, CommonFrameWithJSLinkage, FrameSummary, InterpretedFrame, JavaScriptFrame,
    JavaScriptFrameSummary, JavaScriptStackFrameIterator, StackFrame, UnoptimizedJSFrame, WasmFrame, WasmFrameSummary,
    WasmFrameVtable,
};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::thread_local_top::ThreadLocalTop;
use crate::src::execution::v8threads::ThreadVisitor;
use crate::src::handles::handles::{DirectHandle, Handle, handle};
use crate::src::objects::casting::cast;
use crate::src::objects::debug_objects::DebugInfo;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::objects::Object;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::sandbox::check::sbxcheck_eq;
use crate::src::utils::allocation::Malloced;
use crate::src::wasm::wasm_objects::WasmTrustedInstanceData;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameInspector {
    pub frame: *mut CommonFrame,
    pub inlined_frame_index: i32,
    pub deoptimized_frame: UniquePtrDeoptimizedFrameInfo,
    pub isolate: *mut Isolate,
    pub script: Handle<Script>,
    pub receiver: Handle<Object>,
    pub function: Handle<JSFunction>,
    pub source_position: i32,
    pub is_optimized: bool,
    pub is_constructor: bool,
}

impl FrameInspector {
    #[inline]
    pub unsafe fn get_function(this: *const Self) -> Handle<JSFunction> { (*this).function }

    #[inline]
    pub unsafe fn get_script(this: *mut Self) -> Handle<Script> { (*this).script }

    #[inline]
    pub unsafe fn get_source_position(this: *mut Self) -> i32 { (*this).source_position }

    #[inline]
    pub unsafe fn get_receiver(this: *mut Self) -> Handle<Object> { (*this).receiver }

    #[inline]
    pub unsafe fn inlined_frame_index(this: *const Self) -> i32 { (*this).inlined_frame_index }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedirectActiveFunctions {
    pub base: ThreadVisitor,
    pub shared: Tagged<SharedFunctionInfo>,
    pub mode: RedirectActiveFunctionsMode,
}

impl RedirectActiveFunctions {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ThreadVisitor::destroy(this as *mut ThreadVisitor); }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RedirectActiveFunctionsMode {
    UseOriginalBytecode,
    UseDebugBytecode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedirectActiveFunctionsVtable {
    pub visit_thread: unsafe fn(*mut RedirectActiveFunctions, *mut Isolate, *mut ThreadLocalTop),
    pub destroy: unsafe fn(*mut RedirectActiveFunctions),
    pub delete: unsafe fn(*mut RedirectActiveFunctions),
}

pub static REDIRECT_ACTIVE_FUNCTIONS_VTABLE: rt::Const<(rt::VTable<RedirectActiveFunctionsVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RedirectActiveFunctionsVtable {
            visit_thread: RedirectActiveFunctions::visit_thread,
            destroy: RedirectActiveFunctions::destroy,
            delete: |p0| unsafe {
                RedirectActiveFunctions::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl FrameInspector {
    pub unsafe fn construct(this: *mut Self, frame: *mut CommonFrame, inlined_frame_index: i32, isolate: *mut Isolate) {
        (*this).frame = frame;
        (*this).inlined_frame_index = inlined_frame_index;
        (*this).deoptimized_frame = UniquePtrDeoptimizedFrameInfo::new();
        (*this).isolate = isolate;
        (*this).script = Handle::<Script>::new();
        (*this).receiver = Handle::<Object>::new();
        (*this).function = Handle::<JSFunction>::new();
        (*this).source_position = -1;
        (*this).is_optimized = false;
        (*this).is_constructor = false;
        // Extract the relevant information from the frame summary and discard it.
        rt::object!(summary = FrameSummary::get(frame, inlined_frame_index));
        FrameSummary::ensure_source_positions_available(summary);
        (*this).is_constructor = FrameSummary::is_constructor(summary);
        (*this).source_position = FrameSummary::source_position(summary);
        (*this).script = cast::<Handle<Object>, Handle<Script>, Script, Object>(FrameSummary::script(summary));
        (*this).receiver = FrameSummary::receiver(summary);
        if FrameSummary::is_java_script(summary) {
            (*this).function = JavaScriptFrameSummary::function(FrameSummary::as_java_script(summary));
        }
        let js_frame: *mut JavaScriptFrame = if StackFrame::is_javascript(frame as *const StackFrame) {
            Self::javascript_frame(this)
        } else {
            std::ptr::null_mut::<JavaScriptFrame>()
        };
        (*this).is_optimized = !js_frame.is_null() && JavaScriptFrame::is_optimized(js_frame);
        // Calculate the deoptimized frame.
        if (*this).is_optimized {
            UniquePtrDeoptimizedFrameInfo::reset_ptr_6::<Malloced>(
                &raw mut (*this).deoptimized_frame,
                Deoptimizer::debugger_inspectable_frame(js_frame, inlined_frame_index, isolate),
            );
        }
    }

    /// Destructor needs to be defined in the .cc file, because it instantiates
    /// std::unique_ptr destructors but the types are not known in the header.
    pub unsafe fn destroy(this: *mut Self) {
        UniquePtrDeoptimizedFrameInfo::destroy_8::<Malloced>(&raw mut (*this).deoptimized_frame);
    }
}

impl Destroy<(), (), (), 0, 0, 0> for FrameInspector {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { FrameInspector::destroy(this) }
}

impl FrameInspector {
    pub unsafe fn javascript_frame(this: *mut Self) -> *mut JavaScriptFrame {
        JavaScriptFrame::cast((*this).frame as *mut StackFrame)
    }

    pub unsafe fn get_parameter(this: *mut Self, index: i32) -> Handle<Object> {
        if (*this).is_optimized {
            return DeoptimizedFrameInfo::get_parameter((*this).deoptimized_frame.arrow(), index);
        }
        let object = Self::javascript_frame(this) as *const CommonFrameWithJSLinkage;
        handle::<TaggedObject, Object>(CommonFrameWithJSLinkage::get_parameter(object, index), (*this).isolate)
    }

    pub unsafe fn get_expression(this: *mut Self, index: i32) -> Handle<Object> {
        if (*this).is_optimized {
            DeoptimizedFrameInfo::get_expression((*this).deoptimized_frame.arrow(), index)
        } else {
            handle::<TaggedObject, Object>(CommonFrame::get_expression((*this).frame, index), (*this).isolate)
        }
    }

    pub unsafe fn get_context(this: *mut Self) -> Handle<Object> {
        if (*this).deoptimized_frame.to_bool() {
            DeoptimizedFrameInfo::get_context((*this).deoptimized_frame.arrow())
        } else {
            handle::<TaggedObject, Object>(
                ((**((*this).frame as *const *const CommonFrameVtable)).context)((*this).frame),
                (*this).isolate,
            )
        }
    }

    pub unsafe fn get_function_name(this: *mut Self) -> DirectHandle<String> {
        if Self::is_wasm(this) {
            let wasm_frame = WasmFrame::cast((*this).frame as *mut StackFrame);
            let instance_data = handle::<Tagged<WasmTrustedInstanceData>, WasmTrustedInstanceData>(
                ((**(wasm_frame as *const *const WasmFrameVtable)).trusted_instance_data)(wasm_frame),
                (*this).isolate,
            );
            let top_func_index: i32 = {
                rt::temp!(t, FrameSummary);
                FrameSummary::get(t.p(), wasm_frame as *const CommonFrame, (*this).inlined_frame_index);
                WasmFrameSummary::function_index(FrameSummary::as_wasm(t.live())) as i32
            };
            return get_wasm_function_debug_name(
                (*this).isolate,
                DirectHandle::<WasmTrustedInstanceData>::from_handle(instance_data),
                top_func_index as u32,
            );
        }
        JSFunction::get_debug_name(
            (*this).isolate,
            DirectHandle::<JSFunction>::from_handle((*this).function),
            StrongAlias::<AllowAllocationTag, bool>::from_move(true),
        )
    }

    pub unsafe fn is_wasm(this: *mut Self) -> bool { StackFrame::is_wasm((*this).frame as *const StackFrame) }

    pub unsafe fn is_java_script(this: *mut Self) -> bool {
        StackFrame::is_javascript((*this).frame as *const StackFrame)
    }

    pub unsafe fn parameter_is_shadowed_by_context_local(
        this: *mut Self,
        info: DirectHandle<ScopeInfo>,
        parameter_name: DirectHandle<String>,
    ) -> bool {
        ScopeInfo::context_slot_index(info.arrow().arrow().arrow(), parameter_name.deref()) != -1
    }
}

impl RedirectActiveFunctions {
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        shared: Tagged<SharedFunctionInfo>,
        mode: RedirectActiveFunctionsMode,
    ) {
        *(this as *mut ThreadVisitor) = ThreadVisitor::new();
        (*this).base.vptr = &raw const REDIRECT_ACTIVE_FUNCTIONS_VTABLE.0.0.slots as *const rt::Table;
        (*this).shared = shared;
        (*this).mode = mode;
    }

    pub unsafe fn visit_thread(this: *mut Self, isolate: *mut Isolate, top: *mut ThreadLocalTop) {
        let debug_info = SharedFunctionInfo::get_debug_info((*this).shared.arrow(), isolate);
        let original_bytecode = DebugInfo::original_bytecode_array_isolate(debug_info.arrow(), isolate);
        let debug_bytecode = DebugInfo::debug_bytecode_array_with_isolate(debug_info.arrow(), isolate);
        {
            rt::local!(it = JavaScriptStackFrameIterator::construct_with_top(isolate, top));
            while !JavaScriptStackFrameIterator::done(it) {
                'next: {
                    let frame = JavaScriptStackFrameIterator::frame(it);
                    // Skip live-edited frames, they'll be restarted from scratch anyway.
                    if Debug::should_restart_frame(Isolate::debug(isolate), StackFrame::id(frame as *const StackFrame))
                    {
                        break 'next;
                    }
                    let function: Tagged<JSFunction> = JavaScriptFrame::function(frame);
                    if !StackFrame::is_interpreted(frame as *const StackFrame) {
                        break 'next;
                    }
                    if JSFunction::shared(function.arrow()).base.base.ne((*this).shared.base.base) {
                        break 'next;
                    }
                    let interpreted_frame = frame as *mut InterpretedFrame;
                    if matches!((*this).mode, RedirectActiveFunctionsMode::UseDebugBytecode) {
                        sbxcheck_eq!(
                            UnoptimizedJSFrame::get_bytecode_array(interpreted_frame as *const UnoptimizedJSFrame),
                            original_bytecode,
                            c"interpreted_frame->GetBytecodeArray() == original_bytecode"
                        );
                        InterpretedFrame::patch_bytecode_array(interpreted_frame, debug_bytecode);
                    } else {
                        sbxcheck_eq!(
                            UnoptimizedJSFrame::get_bytecode_array(interpreted_frame as *const UnoptimizedJSFrame),
                            debug_bytecode,
                            c"interpreted_frame->GetBytecodeArray() == debug_bytecode"
                        );
                        InterpretedFrame::patch_bytecode_array(interpreted_frame, original_bytecode);
                    }
                }
                JavaScriptStackFrameIterator::advance(it);
            }
        }
    }
}
