// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/debug/debug.cc, src/debug/debug.h
// What libv8.so has in another form than src/debug/debug.rs, or alone.

use super::*;

impl Debug {
    pub unsafe fn on_exception(
        &self,
        exception: DirectHandle<Object, Handle<Object>>,
        promise: MaybeDirectHandle<JSPromise>,
        exception_type: ExceptionType,
        is_stack_overflow: bool,
    ) {
        // Do not trigger exception event on stack overflow. We cannot perform
        // anything useful for debugging in that situation.
        if is_stack_overflow {
            return;
        }
        // Return if the event has nowhere to go.
        if self.debug_delegate.is_null() {
            return;
        }
        // Return if we are not interested in exception events.
        if !self.break_on_caught_exception && !self.break_on_uncaught_exception {
            return;
        }
        let _scope = rt::scoped(HandleScope::new(self.isolate));
        let mut all_frames_ignored = true;
        let mut is_debuggable = false;
        let uncaught = !self.isolate.walk_call_stack_and_promise_tree(
            promise,
            Ptr::to(
                &mut rt::scoped::<function<*const __policy_storage, *mut PromiseHandler>>(rt::function!({
                    let all_frames_ignored = all_frames_ignored.p();
                    let is_debuggable = is_debuggable.p();
                    move |handler: *mut PromiseHandler| {
                        let handler = *handler;
                        if !handler.async_ {
                            *is_debuggable.m() = true;
                        } else if !*is_debuggable {
                            // Don't bother checking ignore listing if there are no debuggable
                            // frames on the callstack
                            return;
                        }
                        *all_frames_ignored.m() = *all_frames_ignored
                            && self.is_blackboxed(direct_handle_tagged(handler.function_info, self.isolate));
                    }
                }))
                .0,
            ),
        );
        if all_frames_ignored || !is_debuggable {
            return;
        }
        if !uncaught {
            if !self.break_on_caught_exception {
                return;
            }
        } else if !self.break_on_uncaught_exception {
            return;
        }
        {
            rt::local!(it = StackFrameIterator::construct(self.isolate));
            'outer: while !it.done() {
                'next: {
                    if it.frame().is_javascript() {
                        let frame = JavaScriptFrame::cast(it.frame());
                        rt::local!(summaries, FrameSummaries);
                        frame.dyn_summarize(summaries, AllowAllocation::new(true));
                        let _summaries = rt::guard(summaries);
                        if summaries.size() == 0 {
                            break 'next;
                        }
                        let summary = summaries.frames.back_mut();
                        let shared = <DirectHandle<SharedFunctionInfo>>::with_object(
                            summary.as_java_script().function().shared(),
                            self.isolate,
                        );
                        if shared.is_subject_to_debugging() {
                            let mut debug_info = Handle_2::<DebugInfo>::new();
                            rt::scoped!(vector<BreakLocation, allocator<BreakLocation>>, break_locations = vector::<BreakLocation, allocator<BreakLocation>>::new());
                            if to_handle(self.isolate, self.try_get_debug_info(shared.deref()), debug_info.p())
                                && debug_info.has_break_info()
                            {
                                // Enter the debugger.
                                rt::object!(debug_scope = DebugScope::construct(self.p()));
                                BreakLocation::all_at_current_statement(debug_info, frame, break_locations.p());
                            }
                            if self.is_muted_at_any_break_location(shared, break_locations.p()) {
                                return;
                            }
                            // Stop at first debuggable function
                            break 'outer;
                        }
                    } else if it.frame().is_wasm() {
                        let frame = WasmFrame::cast(it.frame());
                        let top_wasm_position: i32 = {
                            rt::object!(t = FrameSummary::get_innermost(frame.cast()));
                            t.as_wasm().source_position()
                        };
                        if self.is_muted_at_wasm_location(frame.script(), top_wasm_position) {
                            return;
                        }
                        // Wasm is always subject to debugging
                        break 'outer;
                    }
                }
                it.advance();
            }
            if it.done() {
                // Do not trigger an event with an empty stack.
                return;
            }
        }
        rt::object!(debug_scope = DebugScope::construct(self.p()));
        let _no_recursive_break = rt::scoped(DisableBreak::new(self.p(), true));
        // An API call inside a restricted API_INTERRUPT (e.g. v8::Script::compile
        // syntax error) can throw with JS frames on the stack and pause here when
        // pause-on-exceptions is active. All optimized JS frames were already
        // lazy-deoptimized above, so re-allow side effects for exception_thrown /
        // pause inspection.
        rt::object!(allow_side_effects = AllowSideEffectsInInterruptHandler::construct_with_isolate(self.isolate));
        let mut promise_object = DirectHandle::<Object, Handle<Object>>::new();
        if !promise.to_handle_js_promise(promise_object.p()) {
            promise_object =
                DirectHandle::<Object, Handle<Object>>::from_handle_undefined(self.isolate.factory().undefined_value());
        }
        self.m().thread_local.step_over_enters_functions = false;
        self.debug_delegate.dyn_exception_thrown(
            Utils::to_local::<NativeContext, _, Context>(self.isolate.native_context()),
            Utils::to_local_object(exception),
            Utils::to_local_object(promise_object),
            uncaught,
            exception_type,
        );
    }
}
