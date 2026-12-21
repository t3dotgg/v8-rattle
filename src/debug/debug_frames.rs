// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/debug/debug-frames.cc, src/debug/debug-frames.h

use std::ptr;
use crate::lib::memory::{default_delete, unique_ptr};
use crate::src::base::logging::{cmp_eq_impl_5, v8_fatal};
use crate::src::base::strong_alias::AllowAllocation;
use crate::src::debug::debug_wasm_objects::get_wasm_function_debug_name;
use crate::src::deoptimizer::deoptimized_frame_info::DeoptimizedFrameInfo;
use crate::src::deoptimizer::deoptimizer::Deoptimizer;
use crate::src::execution::frames::{
    CommonFrame, FrameSummary, InterpretedFrame, JavaScriptFrame, JavaScriptStackFrameIterator, WasmFrame,
};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::thread_local_top::ThreadLocalTop;
use crate::src::execution::v8threads::ThreadVisitor;
use crate::src::handles::handles::{DirectHandle, Handle, Handle_2, handle};
use crate::src::objects::casting::cast;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::objects::Object;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::string::String;
use crate::src::objects::tagged::Tagged;
use crate::src::wasm::wasm_objects::WasmTrustedInstanceData;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::execution::frames::StackFrame};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameInspector {
    pub frame: Ptr<CommonFrame>,
    pub inlined_frame_index: i32,
    pub deoptimized_frame: unique_ptr<DeoptimizedFrameInfo, default_delete<DeoptimizedFrameInfo>>,
    pub isolate: Ptr<Isolate>,
    pub script: Handle_2<Script>,
    pub receiver: Handle<Object>,
    pub function: Handle_2<JSFunction>,
    pub source_position: i32,
    pub is_optimized: bool,
    pub is_constructor: bool,
}

impl FrameInspector {
    #[inline]
    pub unsafe fn get_function(&self) -> Handle_2<JSFunction> { self.function }

    #[inline]
    pub unsafe fn get_script(&self) -> Handle_2<Script> { self.script }

    #[inline]
    pub unsafe fn get_source_position(&self) -> i32 { self.source_position }

    #[inline]
    pub unsafe fn get_receiver(&self) -> Handle<Object> { self.receiver }

    #[inline]
    pub unsafe fn inlined_frame_index(&self) -> i32 { self.inlined_frame_index }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RedirectActiveFunctions {
    pub base: ThreadVisitor,
    pub shared: Tagged<SharedFunctionInfo>,
    pub mode: RedirectActiveFunctionsMode,
}

rt::derives!(RedirectActiveFunctions, base: ThreadVisitor);

impl RedirectActiveFunctions {
    #[inline]
    pub unsafe fn destroy(&self) { ThreadVisitor::destroy(self); }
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
        type_info: ptr::null(),
        slots: RedirectActiveFunctionsVtable {
            visit_thread: |p0, p1, p2| unsafe { (*p0).visit_thread(Ptr::new(p1), Ptr::new(p2)) },
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
        },
    },));

impl FrameInspector {
    pub unsafe fn construct(&self, frame: Ptr<CommonFrame>, inlined_frame_index: i32, isolate: Ptr<Isolate>) {
        self.m().frame = frame;
        self.m().inlined_frame_index = inlined_frame_index;
        self.m().deoptimized_frame = unique_ptr::<DeoptimizedFrameInfo, default_delete<DeoptimizedFrameInfo>>::new();
        self.m().isolate = isolate;
        self.m().script = Handle_2::<Script>::new();
        self.m().receiver = Handle::<Object>::new();
        self.m().function = Handle_2::<JSFunction>::new();
        self.m().source_position = -1;
        self.m().is_optimized = false;
        self.m().is_constructor = false;
        // Extract the relevant information from the frame summary and discard it.
        rt::object!(summary = FrameSummary::get(frame, inlined_frame_index));
        summary.ensure_source_positions_available();
        self.m().is_constructor = summary.is_constructor();
        self.m().source_position = summary.source_position();
        self.m().script = cast::<Script, Object, _, Handle_2<Script>>(summary.script());
        self.m().receiver = summary.receiver();
        if summary.is_java_script() {
            self.m().function = summary.as_java_script().function();
        }
        let js_frame: Ptr<JavaScriptFrame> = if frame.is_javascript() { self.javascript_frame() } else { Ptr::null() };
        rt::dcheck!(!js_frame.is_null() || StackFrame::is_wasm(&*frame));
        self.m().is_optimized = !js_frame.is_null() && js_frame.is_optimized();
        // Calculate the deoptimized frame.
        if self.is_optimized {
            rt::dcheck!(!js_frame.is_null());
            self.deoptimized_frame.reset::<(), (), (), ()>(Deoptimizer::debugger_inspectable_frame(
                js_frame,
                inlined_frame_index,
                isolate,
            ));
        }
    }

    /// Destructor needs to be defined in the .cc file, because it instantiates
    /// std::unique_ptr destructors but the types are not known in the header.
    pub unsafe fn destroy(&self) { self.deoptimized_frame.destroy::<(), (), (), ()>(); }

    pub unsafe fn javascript_frame(&self) -> Ptr<JavaScriptFrame> { JavaScriptFrame::cast(self.frame.cast()) }

    pub unsafe fn get_parameter(&self, index: i32) -> Handle<Object> {
        if self.is_optimized {
            return self.deoptimized_frame.get_parameter(index);
        }
        rt::dcheck!(self.is_java_script());
        handle(self.javascript_frame().get_parameter(index), self.isolate)
    }

    pub unsafe fn get_expression(&self, index: i32) -> Handle<Object> {
        if self.is_optimized {
            self.deoptimized_frame.get_expression(index)
        } else {
            handle::<_, Handle<Object>>(self.frame.get_expression(index), self.isolate)
        }
    }

    pub unsafe fn get_context(&self) -> Handle<Object> {
        if self.deoptimized_frame.to_bool() {
            self.deoptimized_frame.get_context()
        } else {
            handle::<_, Handle<Object>>(self.frame.dyn_context(), self.isolate)
        }
    }

    pub unsafe fn get_function_name(&self) -> DirectHandle<String> {
        if self.is_wasm() {
            let wasm_frame = WasmFrame::cast(self.frame.cast());
            let instance_data =
                handle::<_, Handle_2<WasmTrustedInstanceData>>(wasm_frame.dyn_trusted_instance_data(), self.isolate);
            let top_func_index: i32 = {
                rt::object!(t = FrameSummary::get(wasm_frame.cast(), self.inlined_frame_index));
                t.as_wasm().function_index() as i32
            };
            return get_wasm_function_debug_name(
                self.isolate,
                DirectHandle::from_handle(instance_data),
                top_func_index as u32,
            );
        }
        JSFunction::get_debug_name(self.isolate, DirectHandle::from_handle(self.function), AllowAllocation::new(true))
    }

    pub unsafe fn is_wasm(&self) -> bool { self.frame.is_wasm() }

    pub unsafe fn is_java_script(&self) -> bool { self.frame.is_javascript() }

    pub unsafe fn parameter_is_shadowed_by_context_local(
        &self,
        info: DirectHandle<ScopeInfo>,
        parameter_name: DirectHandle<String>,
    ) -> bool {
        info.context_slot_index(parameter_name.deref()) != -1
    }
}

impl RedirectActiveFunctions {
    pub unsafe fn construct(
        &self,
        isolate: Ptr<Isolate>,
        shared: Tagged<SharedFunctionInfo>,
        mode: RedirectActiveFunctionsMode,
    ) {
        *self.p().cast::<ThreadVisitor>().m() = ThreadVisitor::new();
        self.m().vptr = Ptr::new(rt::table!(REDIRECT_ACTIVE_FUNCTIONS_VTABLE));
        self.m().shared = shared;
        self.m().mode = mode;
        // DCHECK(shared->has_bytecode_array());
        // DCHECK(shared->has_debug_info(isolate));
    }

    pub unsafe fn visit_thread(&self, isolate: Ptr<Isolate>, top: Ptr<ThreadLocalTop>) {
        let debug_info = self.shared.get_debug_info(isolate);
        let original_bytecode = debug_info.original_bytecode_array_isolate(isolate);
        let debug_bytecode = debug_info.debug_bytecode_array_with_isolate(isolate);
        rt::local!(it = JavaScriptStackFrameIterator::construct_with_top(isolate, top));
        while !it.done() {
            'next: {
                let frame = it.frame();
                // Skip live-edited frames, they'll be restarted from scratch anyway.
                if isolate.debug().should_restart_frame(frame.id()) {
                    break 'next;
                }
                let function = frame.function();
                if !frame.is_interpreted() {
                    break 'next;
                }
                if function.shared().base.base.ne(self.shared.base.base) {
                    break 'next;
                }
                let interpreted_frame = frame.cast::<InterpretedFrame>();
                if matches!(self.mode, RedirectActiveFunctionsMode::UseDebugBytecode) {
                    let _cmp = cmp_eq_impl_5(interpreted_frame.get_bytecode_array(), original_bytecode);
                    rt::check!(_cmp, v8_fatal, c"interpreted_frame->GetBytecodeArray() == original_bytecode");
                    interpreted_frame.patch_bytecode_array(debug_bytecode);
                } else {
                    let _cmp = cmp_eq_impl_5(interpreted_frame.get_bytecode_array(), debug_bytecode);
                    rt::check!(_cmp, v8_fatal, c"interpreted_frame->GetBytecodeArray() == debug_bytecode");
                    interpreted_frame.patch_bytecode_array(original_bytecode);
                }
            }
            it.advance();
        }
    }
}
